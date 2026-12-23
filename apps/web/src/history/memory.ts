// What this device remembers about the encryption of an account, so that a server cannot take it
// back later. Nothing here is secret. It stays after signing out.

import { readItem, writeItem } from "@web/storage";
import { z } from "zod";

const memorySchema = z.object({
  /** The highest version of the vault that a key checked here. */
  epoch: z.number(),
  /** Whether the account was encrypted at the last look, also when it was only seen locked. */
  isOn: z.boolean(),
  /** The key that every chapter once had. Nothing with an earlier key opens after that. */
  settled: z.string().nullable(),
  /** The newest edit of each chapter that was read or written here, or `GONE`. */
  edits: z.record(z.string(), z.number()),
});
type Remembered = z.infer<typeof memorySchema>;

/** The edit of a chapter that was deleted here, higher than any other. */
export const GONE = Number.MAX_SAFE_INTEGER;
const NOTHING: Remembered = { epoch: 0, isOn: false, settled: null, edits: {} };

function parse(text: string | null): Remembered {
  try {
    return memorySchema.parse(JSON.parse(text ?? ""));
  } catch {
    return NOTHING;
  }
}

export type Memory = ReturnType<typeof createMemory>;

/** `account` names the server and the person, as this device knows them. */
export function createMemory(account: string) {
  const storageKey = `homebeats.history.${account}`;
  // Read again each time, because other tabs write it too.
  const get = () => parse(readItem(storageKey));
  const set = (changes: Partial<Remembered>) => {
    const next = JSON.stringify({ ...get(), ...changes });
    if (next !== readItem(storageKey)) writeItem(storageKey, next);
  };
  return {
    get,
    set,
    saw: (epoch: number) => set({ epoch: Math.max(epoch, get().epoch) }),
    setEdit: (id: string, edit: number) => set({ edits: { ...get().edits, [id]: edit } }),
    /** Encryption ended. A later vault is above `epoch`. */
    end: (epoch: number) => set({ ...NOTHING, epoch: Math.max(epoch, get().epoch) }),
    clear: () => writeItem(storageKey, null),
  };
}
