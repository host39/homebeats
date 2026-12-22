// What a password unlocks beside the sign-in: only this side of OPAQUE learns the export key, which
// opens the password slot of the vault. It stays in memory, until the person signs out.

import { getToken, subscribeToken } from "@web/auth/token";

/** The newest first. Older ones open a slot that was made before the password changed. */
let keys: Uint8Array[] = [];
let signedIn = getToken() !== null;
const listeners = new Set<() => void>();

/** Base64url without padding, as OPAQUE's library answers it. */
function decode(text: string): Uint8Array {
  const base64 = text.replaceAll("-", "+").replaceAll("_", "/");
  return Uint8Array.from(atob(base64), (letter) => letter.charCodeAt(0));
}

export function keepExportKey(text: string): void {
  const key = decode(text);
  const same = keys.find((kept) => kept.every((byte, index) => byte === key[index]));
  keys = [same ?? key, ...keys.filter((kept) => kept !== same)];
  // Before the sign-in is complete, nobody can use it yet.
  if (signedIn) for (const listener of listeners) listener();
}

export function exportKeys(): Uint8Array[] {
  return keys;
}

/** Calls `listener` when the signed-in person proved or changed the password. */
export function subscribeExportKeys(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

subscribeToken(() => {
  signedIn = getToken() !== null;
  if (!signedIn) keys = [];
});
