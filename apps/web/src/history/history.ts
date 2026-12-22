// The history of one account on this device. It keeps plays here until they can be encrypted, and
// syncs the encrypted chapters. Counts are calculated here, and the server never learns one. See
// docs/adr/016-play-history.md.

import { ApiError } from "@web/api/client";
import { deleteChapter, fetchChapter, fetchChapters, saveChapter } from "@web/api/history";
import { distribute, pad, read } from "@web/history/chapters";
import type { LocalPlay, LocalPlays } from "@web/history/local";
import { merge } from "@web/history/plays";
import { createVault, explain, type KeyStore, type Status, type Vault } from "@web/history/vault";
import { currentPlayId, type Play } from "@web/player/listening";

type Chapter = {
  version: string;
  kid: string;
  /** `null` for a chapter that no key of this device opens. */
  plays: Play[] | null;
};

export type HistoryState = {
  /** `loading` until the server was asked once. */
  status: Status | "loading";
  /** Every play this device can read, the newest first. */
  plays: Play[];
  /** How many plays wait on this device to be encrypted. */
  waiting: number;
  /** Chapters on the server that no key opens. */
  unreadable: number;
  slots: Vault["slots"];
  /** Why the last sync failed. */
  problem: string | null;
};

export const NO_HISTORY: HistoryState = {
  status: "loading",
  plays: [],
  waiting: 0,
  unreadable: 0,
  slots: [],
  problem: null,
};

/** How often a change is tried again when other devices write at the same time. */
const ATTEMPTS = 5;
/** Refusals after which the vault or the chapters are read again. */
const OUTDATED = ["HISTORY_CONFLICT", "ENCRYPTION_KEY_REPLACED", "ENCRYPTION_OFF"];

const isOutdated = (error: unknown) =>
  error instanceof ApiError && OUTDATED.includes(error.code ?? "");

export type History = ReturnType<typeof createHistory>;

export function createHistory(
  account: { id: string; username: string },
  local: LocalPlays,
  announce: () => void,
  keys?: KeyStore
) {
  const vault = createVault(account, keys);
  const chapters = new Map<string, Chapter>();
  let kept: LocalPlay[] = [];
  let state = NO_HISTORY;
  let asked = false;
  let last: Promise<unknown> = Promise.resolve();

  async function publish(problem: string | null) {
    kept = await local.all();
    const all = [...chapters.values()];
    // What was read stays in memory for the way back, and is not shown while it is locked.
    const readable = vault.status === "unlocked" ? all.flatMap(({ plays }) => plays ?? []) : [];
    state = {
      status: asked ? vault.status : "loading",
      plays: merge([...readable, ...kept.map(({ play }) => play)]),
      waiting: kept.length,
      unreadable: all.filter(({ plays }) => plays === null).length,
      slots: vault.slots,
      problem,
    };
    announce();
  }

  /** One thing after the other, and what the screens show follows. */
  function run<T>(work: () => Promise<T>, quiet = false): Promise<T> {
    const result = last.then(async () => {
      try {
        const answer = await work();
        await publish(quiet ? state.problem : null);
        return answer;
      } catch (error) {
        const problem = explain(error);
        await publish(quiet ? state.problem : problem);
        throw new Error(problem, { cause: error });
      }
    });
    last = result.catch(() => undefined);
    return result;
  }

  async function follow() {
    await vault.follow();
    asked = true;
  }

  function open(id: string, envelope: { kid: string; sealed: string }): Play[] | null {
    try {
      return read(vault.open(id, envelope));
    } catch {
      return null;
    }
  }

  /** Reads what changed on the server. */
  async function pull() {
    const listed = await fetchChapters();
    const ids = new Set(listed.map(({ id }) => id));
    for (const id of chapters.keys()) if (!ids.has(id)) chapters.delete(id);
    for (const { id, version } of listed) {
      const known = chapters.get(id);
      if (known?.version === version && known.plays) continue;
      const chapter = await fetchChapter(id);
      if (!chapter) chapters.delete(id);
      else {
        const { kid, sealed } = chapter;
        chapters.set(id, { version: chapter.version, kid, plays: open(id, { kid, sealed }) });
      }
    }
  }

  async function write(id: string, plays: Play[]) {
    const replaces = chapters.get(id)?.version ?? null;
    if (plays.length > 0) {
      const { kid, sealed } = vault.seal(id, pad(plays));
      const version = await saveChapter(id, { replaces, kid, sealed });
      chapters.set(id, { version, kid, plays });
    } else if (replaces) {
      await deleteChapter(id, replaces);
      chapters.delete(id);
    }
  }

  /** Does `work` on what the server has now, and again when another device was faster. */
  async function onLatest(work: () => Promise<void>) {
    for (let attempt = 1; vault.status === "unlocked"; attempt += 1) {
      await pull();
      try {
        await work();
        return;
      } catch (error) {
        if (!isOutdated(error) || attempt === ATTEMPTS) throw error;
        await follow();
      }
    }
  }

  const readable = () =>
    [...chapters].flatMap(([id, { kid, plays }]) => (plays ? [{ id, kid, plays }] : []));

  /** Encrypts the plays that wait, and chapters that still have an older key. */
  async function push() {
    const waiting = (await local.all()).filter(({ id }) => id !== currentPlayId());
    const added = waiting.map(({ play }) => play);
    const changed = distribute(readable(), added, vault.kid, vault.newId);
    for (const [id, plays] of changed) await write(id, plays);
    await local.drop(waiting);
  }

  async function syncNow() {
    await follow();
    // Another device sent something while encryption was turned off. The key still opens it.
    if (vault.status === "off" && vault.hasKeys) {
      await bringHome();
      await vault.forget();
    }
    await onLatest(push);
  }

  /** Moves a chapter to this device. The answer to a lost race is to read it again. */
  async function takeHome(id: string, plays: Play[]) {
    await local.put(plays);
    try {
      await write(id, []);
    } catch (error) {
      if (!isOutdated(error)) throw error;
    }
  }

  /** Brings every chapter to this device and deletes it on the server. */
  async function bringHome() {
    await pull();
    while (chapters.size > 0) {
      const open = readable();
      if (open.length < chapters.size) {
        throw new Error(
          "A part of the history does not open with your key. Delete the whole history first."
        );
      }
      for (const { id, plays } of open) await takeHome(id, plays);
      await pull();
    }
  }

  /** A change of the vault, and a sync that finishes what it started. */
  const secure = (change: () => Promise<void>) =>
    run(async () => {
      try {
        await change();
      } catch (error) {
        // The answer may have got lost after the server did it.
        await syncNow().catch(() => undefined);
        throw error;
      }
      await syncNow();
    });

  return {
    vault,
    get state() {
      return state;
    },
    /** Shows what is on this device before the server answers. */
    start: () => run(async () => undefined),
    sync: () => run(syncNow),
    secure,
    add: (play: Play) => run(() => local.put([play]), true),

    /** Deletes the plays that `chosen` picks, everywhere. */
    remove: (chosen: (play: Play) => boolean) =>
      run(async () => {
        await follow();
        if (vault.status === "locked" || vault.status === "unproven") {
          throw new Error("Unlock your history first.");
        }
        await onLatest(async () => {
          for (const { id, plays } of readable()) {
            const rest = plays.filter((play) => !chosen(play));
            if (rest.length < plays.length) await write(id, rest);
          }
        });
        const plays = (await local.all()).filter(({ play }) => chosen(play));
        await local.remove(plays.map(({ id }) => id));
      }),

    /** Works without the key too, for a history that nobody can open any more. */
    removeAll: () =>
      run(async () => {
        await follow();
        for (const { id, version } of await fetchChapters()) await deleteChapter(id, version);
        chapters.clear();
        const plays = await local.all();
        await local.remove(plays.map(({ id }) => id));
      }),

    /** Turns encryption off: the history comes to this device and leaves the server. */
    turnOff: () =>
      run(async () => {
        await follow();
        if (vault.status !== "unlocked") throw new Error("Unlock your history first.");
        await bringHome();
        await vault.disable();
        await syncNow();
      }),
  };
}
