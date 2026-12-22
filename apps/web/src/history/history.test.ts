import { readFile } from "node:fs/promises";
import path from "node:path";
import { loadVault, newRecoveryKey } from "@rsauth/vault";
import { beforeAll, beforeEach, describe, expect, test } from "@rstest/core";
import { keepExportKey } from "@web/auth/exportKeys";
import { createHistory } from "@web/history/history";
import { memoryPlays } from "@web/history/local";
import { mostPlayed, onThisDay } from "@web/history/plays";
import { fakeServer } from "@web/history/server.testing";
import type { KeyStore } from "@web/history/vault";
import type { Play } from "@web/player/listening";

let accounts = 0;
let account: { id: string; username: string };
let server: ReturnType<typeof fakeServer>;
let recovery: string;

beforeAll(async () => {
  const pkg = path.resolve("../../packages/vault/pkg/rsauth_vault_wasm_bg.wasm");
  await loadVault(await readFile(pkg));
});

function newAccount() {
  accounts += 1;
  account = { id: `account-${accounts}`, username: "alice" };
  server = fakeServer();
  globalThis.fetch = server.fetch;
  recovery = newRecoveryKey();
}
beforeEach(newAccount);

function device(local = memoryPlays(), keys?: KeyStore) {
  return createHistory(account, local, () => undefined, keys);
}

/** The secret store of one device. */
function secretStore() {
  let kept: string | null = null;
  return {
    read: async () => kept,
    write: async (key: string) => {
      kept = key;
    },
    remove: async () => {
      kept = null;
    },
  };
}

function play(id: string, changes: Partial<Play> = {}): Play {
  const track = { trackId: `track-${id}`, title: `Secret ${id}`, artist: "Somebody" };
  return { id, ...track, at: Date.parse("2026-03-01T20:00:00Z"), listenedMs: 200_000, ...changes };
}

const ids = (history: ReturnType<typeof device>) => history.state.plays.map(({ id }) => id).sort();
const names = (count: number) => Array.from({ length: count }, (_, index) => `play-${index}`);

/** A device with encryption on and `count` plays on the server. */
async function encrypted(count = 2) {
  const first = device();
  for (const id of names(count)) await first.add(play(id));
  await first.sync();
  await first.secure(() => first.vault.create(recovery, false, "token"));
  return first;
}

async function secondDevice() {
  const second = device();
  await second.sync();
  await second.secure(() => second.vault.unlock({ recovery }));
  return second;
}

test("without encryption, nothing is sent", async () => {
  const history = device();
  await history.add(play("one"));
  await history.sync();
  expect(history.state).toMatchObject({ status: "off", waiting: 1 });
  expect(ids(history)).toEqual(["one"]);
  expect(server.chapters.size).toBe(0);
  await history.remove(({ id }) => id === "one");
  expect(ids(history)).toEqual([]);
});

test("another device reads the history after it is unlocked, and sends its own plays", async () => {
  const first = await encrypted();
  expect(first.state).toMatchObject({ status: "unlocked", waiting: 0 });

  const second = device();
  await second.add(play("offline"));
  await second.sync();
  expect(second.state).toMatchObject({ status: "locked", waiting: 1 });
  expect(ids(second)).toEqual(["offline"]);
  await second.secure(() => second.vault.unlock({ recovery }));
  expect(ids(second)).toEqual(["offline", "play-0", "play-1"]);

  await first.sync();
  expect(ids(first)).toEqual(["offline", "play-0", "play-1"]);
  expect(server.chapters.size).toBe(1);
});

test("the server sees neither a play nor how many there are", async () => {
  await encrypted(1);
  const [one] = [...server.chapters.values()];
  newAccount();
  await encrypted(120);
  const [many] = [...server.chapters.values()];
  expect(many?.sealed.length).toBe(one?.sealed.length);
  // The server refuses more.
  expect(many?.sealed.length).toBeLessThan(100_000);
  expect(JSON.stringify([...server.chapters])).not.toContain("track");
});

test("a long history takes several chapters of one size", async () => {
  const names = Array.from({ length: 900 }, (_, index) => `play-${index}`);
  const history = device();
  await Promise.all(names.map((id) => history.add(play(id, { title: 'é"\\\u0001'.repeat(9) }))));
  await history.secure(() => history.vault.create(recovery, false, "token"));
  expect(server.chapters.size).toBeGreaterThan(2);
  const sizes = new Set([...server.chapters.values()].map(({ sealed }) => sealed.length));
  expect(sizes.size).toBe(1);
  expect(ids(await secondDevice())).toHaveLength(900);
});

test("two devices that write at the same time lose nothing", async () => {
  const first = await encrypted();
  const second = await secondDevice();
  await first.add(play("from-first"));
  await second.add(play("from-second"));
  server.before("PUT", /history/, () => second.sync());
  await first.sync();
  await second.sync();
  const all = ["from-first", "from-second", "play-0", "play-1"];
  expect(ids(first)).toEqual(all);
  expect(ids(second)).toEqual(all);
});

test("a deleted play is gone everywhere, and the whole history goes without the key", async () => {
  const first = await encrypted();
  const second = await secondDevice();
  await first.remove(({ id }) => id === "play-0");
  await second.sync();
  expect(ids(second)).toEqual(["play-1"]);
  await first.remove(({ id }) => id === "play-1");
  expect(server.chapters.size).toBe(0);

  await first.add(play("again"));
  await first.sync();
  const locked = device();
  await locked.sync();
  await expect(locked.remove(() => true)).rejects.toThrow("Unlock");
  await locked.removeAll();
  expect(server.chapters.size).toBe(0);
});

test("a new key encrypts everything again, and the old recovery key ends", async () => {
  const first = await encrypted();
  const second = await secondDevice();
  const old = recovery;
  recovery = newRecoveryKey();
  await first.secure(() => first.vault.rotate(recovery, false));
  expect([...server.chapters.values()].every(({ kid }) => kid === server.kid)).toBe(true);

  await second.add(play("later"));
  await second.sync();
  expect(second.state).toMatchObject({ status: "locked", waiting: 1 });
  await expect(second.secure(() => second.vault.unlock({ recovery: old }))).rejects.toThrow(
    "not right"
  );
  await second.secure(() => second.vault.unlock({ recovery }));
  expect(ids(second)).toEqual(["later", "play-0", "play-1"]);
});

test("a native app keeps the key between two starts, until it ends", async () => {
  const first = await encrypted();
  const store = secretStore();
  const app = async () => {
    const history = device(memoryPlays(), store);
    await history.sync();
    return history;
  };
  const before = await app();
  expect(before.state.status).toBe("locked");
  await before.secure(() => before.vault.unlock({ recovery }));
  expect(ids(await app())).toEqual(["play-0", "play-1"]);

  recovery = newRecoveryKey();
  await first.secure(() => first.vault.rotate(recovery, false));
  const replaced = await app();
  expect(replaced.state.status).toBe("locked");
  await replaced.secure(() => replaced.vault.unlock({ recovery }));
  expect((await app()).state.status).toBe("unlocked");

  await first.turnOff();
  expect((await app()).state.status).toBe("off");
  expect(await store.read()).toBeNull();
  expect((await app()).state.status).toBe("off");
});

test("the password unlocks, also after it changed", async () => {
  const password = (letter: string) => `${letter.repeat(85)}A`;
  keepExportKey(password("B"));
  const first = await encrypted();
  await first.secure(() => first.vault.addPassword());
  const second = device();
  await second.sync();
  expect(second.state.status).toBe("unlocked");

  // The change leaves both, the new one first.
  keepExportKey(password("C"));
  const third = device();
  await third.sync();
  expect(third.state.status).toBe("unlocked");
  const [slot] = third.state.slots.filter(({ kind }) => kind === "password");
  await third.secure(() => third.vault.remove(slot?.id ?? ""));
  const fourth = device();
  await fourth.sync();
  expect(fourth.state.status).toBe("locked");
});

test("a chapter that was changed or moved on the server does not open", async () => {
  await encrypted();
  const [[id, chapter] = ["", undefined]] = [...server.chapters];
  if (!chapter) throw new Error("There is no chapter.");
  server.chapters.delete(id);
  server.chapters.set(crypto.randomUUID(), chapter);
  const second = await secondDevice();
  expect(second.state).toMatchObject({ unreadable: 1, plays: [] });
  await expect(second.turnOff()).rejects.toThrow("does not open");
  expect(server.chapters.size).toBe(1);
});

test("a server that denies the vault gets nothing", async () => {
  await encrypted();
  server.denyVault();
  const second = device();
  await second.add(play("private"));
  await second.sync();
  expect(second.state.status).toBe("unproven");
  await second.secure(second.vault.forget);
  expect(second.state).toMatchObject({ status: "off", waiting: 1 });
});

test("turning encryption off keeps what another device sends at the last moment", async () => {
  const first = await encrypted();
  const second = await secondDevice();
  await second.add(play("last"));
  server.before("POST", /disable/, () => second.sync());
  await first.turnOff();
  expect(first.state).toMatchObject({ status: "off", waiting: 3 });
  expect(ids(first)).toEqual(["last", "play-0", "play-1"]);
  expect(server.chapters.size).toBe(0);
  await second.sync();
  expect(second.state.status).toBe("off");
});

describe("a connection that ends at any request", () => {
  type Step = {
    begin: () => Promise<ReturnType<typeof device>>;
    work: (history: ReturnType<typeof device>) => Promise<unknown>;
    status: string;
  };
  const steps: Record<string, Step> = {
    "turning on": {
      begin: async () => {
        const history = device();
        for (const id of names(2)) await history.add(play(id));
        await history.sync();
        return history;
      },
      work: (history) => history.secure(() => history.vault.create(recovery, false, "token")),
      status: "unlocked",
    },
    "sending plays": {
      begin: async () => {
        const history = await encrypted(1);
        await history.add(play("play-1"));
        return history;
      },
      work: (history) => history.sync(),
      status: "unlocked",
    },
    "replacing the key": {
      begin: () => encrypted(2),
      work: (history) => history.secure(() => history.vault.rotate(recovery, false)),
      status: "unlocked",
    },
    "turning off": {
      begin: () => encrypted(2),
      work: (history) => history.turnOff(),
      status: "off",
    },
  };

  /** Whether the work ended before the connection did. */
  async function interrupt(step: Step, request: number, when: "request" | "response") {
    newAccount();
    const history = await step.begin();
    server.failAt(request, when);
    const finished = await step.work(history).then(
      () => true,
      () => false
    );
    server.recover();
    await history.sync();
    expect(ids(history)).toEqual(["play-0", "play-1"]);
    if (history.state.status !== step.status) await step.work(history);
    expect(history.state.status).toBe(step.status);
    expect(ids(history)).toEqual(["play-0", "play-1"]);
    expect(server.chapters.size).toBe(step.status === "off" ? 0 : 1);
    return finished;
  }

  for (const [name, step] of Object.entries(steps)) {
    test.each(["request", "response"] as const)(`${name}, lost %s`, async (when) => {
      let request = 1;
      while (!(await interrupt(step, request, when))) request += 1;
      expect(request).toBeGreaterThan(2);
    });
  }
});

test("counts come from the plays", () => {
  const plays = [
    play("3", { trackId: "b", at: Date.parse("2026-03-02T12:00:00") }),
    play("2", { trackId: "a", at: Date.parse("2025-03-02T12:00:00") }),
    play("1", { trackId: "b", at: Date.parse("2025-03-01T12:00:00") }),
  ];
  expect(mostPlayed(plays).map(({ trackId, count }) => [trackId, count])).toEqual([
    ["b", 2],
    ["a", 1],
  ]);
  const today = new Date("2026-03-02T08:00:00");
  expect(onThisDay(plays, today).map(({ id }) => id)).toEqual(["2"]);
});
