import type { UserResponse } from "@rsauth/contracts";
import { deviceKeys } from "@web/api/device";
import { signOut } from "@web/auth/account";
import { subscribeExportKeys } from "@web/auth/exportKeys";
import { toUsername } from "@web/auth/token";
import { DEVICE_URL } from "@web/config";
import { createHistory, type History, type HistoryState, NO_HISTORY } from "@web/history/history";
import { memoryPlays, storedPlays } from "@web/history/local";
import { useServer } from "@web/hooks/useDevice";
import { log } from "@web/logging";
import { stopListening, subscribePlays } from "@web/player/listening";
import { getPreferences } from "@web/preferences";
import { useEffect, useSyncExternalStore } from "react";

/** Plays leave the device in batches, so that the time of an upload says little about them. */
const SYNC_EVERY_MS = 15 * 60_000;
/** Signing out does not wait longer than this for the last sync. */
const LAST_SYNC_MS = 4000;

let open: History | undefined;
const listeners = new Set<() => void>();

function announce(): void {
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

export function useHistoryState(): HistoryState {
  return useSyncExternalStore(subscribe, () => open?.state ?? NO_HISTORY);
}

/** The history of the signed-in person, for screens inside the shell. */
export function getHistory(): History {
  if (!open) throw new Error("The history is not open yet.");
  return open;
}

/** The screen that shows the history also shows why a sync failed. */
export function syncHistory(): void {
  open?.sync().catch(() => log("warn", "web.history.sync.failed"));
}

/** Keeps the history of `user` while the app is open. */
export function useHistoryKeeper({ id, username }: UserResponse): void {
  const server = useServer();
  // Never the id, which the server could answer differently tomorrow.
  const key = `${server} ${toUsername(username)}`;
  useEffect(() => {
    if (!server) return;
    const local = "indexedDB" in globalThis ? storedPlays(key) : memoryPlays();
    const history = createHistory(
      { key, id, username },
      local,
      announce,
      DEVICE_URL ? deviceKeys : undefined
    );
    open = history;
    history.start().catch(() => log("warn", "web.history.open.failed"));
    syncHistory();
    const timer = setInterval(syncHistory, SYNC_EVERY_MS);
    const endPlays = subscribePlays((play) => {
      if (!getPreferences().keepHistory) return;
      history.add(play).catch(() => log("warn", "web.history.play.failed"));
    });
    const endKeys = subscribeExportKeys(syncHistory);
    return () => {
      clearInterval(timer);
      endPlays();
      endKeys();
      open = undefined;
      announce();
    };
  }, [server, key, id, username]);
}

/** Signs out after a last sync, because the key goes with the session. */
export async function leave(): Promise<void> {
  stopListening();
  const timeout = new Promise((resolve) => setTimeout(resolve, LAST_SYNC_MS));
  await Promise.race([open?.sync().catch(() => undefined), timeout]);
  await signOut();
}
