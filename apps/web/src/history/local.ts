// Plays that are only on this device: all of them while encryption is off, and otherwise those
// that wait for the next sync.

import type { Play } from "@web/player/listening";
import { randomId } from "@web/randomId";

export type LocalPlay = {
  account: string;
  id: string;
  /** Another one after every change, so that nobody deletes a play that changed meanwhile. */
  stamp: string;
  play: Play;
};

export type LocalPlays = {
  all: () => Promise<LocalPlay[]>;
  put: (plays: Play[]) => Promise<void>;
  /** Deletes plays that did not change since they were read. */
  drop: (plays: LocalPlay[]) => Promise<void>;
  remove: (ids: string[]) => Promise<void>;
};

const DATABASE = "homebeats";
const STORE = "plays";

const done = (transaction: IDBTransaction) =>
  new Promise<void>((resolve, reject) => {
    transaction.oncomplete = () => resolve();
    transaction.onabort = () => reject(transaction.error);
    transaction.onerror = () => reject(transaction.error);
  });

let opened: Promise<IDBDatabase> | undefined;

function database(): Promise<IDBDatabase> {
  opened ??= new Promise<IDBDatabase>((resolve, reject) => {
    const request = indexedDB.open(DATABASE, 1);
    request.onupgradeneeded = () => {
      const store = request.result.createObjectStore(STORE, { keyPath: ["account", "id"] });
      store.createIndex("account", "account");
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  }).catch((error: unknown) => {
    opened = undefined;
    throw error;
  });
  return opened;
}

const stamped = (account: string, play: Play): LocalPlay => ({
  account,
  id: play.id,
  stamp: randomId(),
  play,
});

/** The plays of `account` in the browser's own database. */
export function storedPlays(account: string): LocalPlays {
  const change = async (work: (store: IDBObjectStore) => void) => {
    const transaction = (await database()).transaction(STORE, "readwrite");
    work(transaction.objectStore(STORE));
    await done(transaction);
  };
  return {
    async all() {
      const transaction = (await database()).transaction(STORE);
      const request = transaction.objectStore(STORE).index("account").getAll(account);
      await done(transaction);
      return request.result as LocalPlay[];
    },
    put: (plays) =>
      change((store) => {
        for (const play of plays) store.put(stamped(account, play));
      }),
    drop: (plays) =>
      change((store) => {
        for (const { id, stamp } of plays) {
          const request = store.get([account, id]);
          request.onsuccess = () => {
            if ((request.result as LocalPlay | undefined)?.stamp === stamp) {
              store.delete([account, id]);
            }
          };
        }
      }),
    remove: (ids) =>
      change((store) => {
        for (const id of ids) store.delete([account, id]);
      }),
  };
}

/** The same in memory, for tests and browsers without a database. */
export function memoryPlays(): LocalPlays {
  const kept = new Map<string, LocalPlay>();
  return {
    all: async () => [...kept.values()],
    async put(plays) {
      for (const play of plays) kept.set(play.id, stamped("", play));
    },
    async drop(plays) {
      for (const { id, stamp } of plays) if (kept.get(id)?.stamp === stamp) kept.delete(id);
    },
    async remove(ids) {
      for (const id of ids) kept.delete(id);
    },
  };
}
