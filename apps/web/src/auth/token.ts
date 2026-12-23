// The session token. It lives in `localStorage`, so people stay signed in. The server sends a
// strict Content-Security-Policy, and the app loads no scripts of others that could read it.

import { readItem, writeItem } from "@web/storage";

const TOKEN_KEY = "homebeats.token";
const USERNAME_KEY = "homebeats.username";

const listeners = new Set<() => void>();
let current = readItem(TOKEN_KEY);

export function getToken(): string | null {
  return current;
}

/** The name that the person typed to sign in, which no answer of the server can change. */
export function getUsername(): string | null {
  return readItem(USERNAME_KEY);
}

/** Usernames that differ only in case or spaces around them are one account. */
export const toUsername = (typed: string) => typed.trim().toLowerCase();

/** Signs in as `username` with `token`. */
export function startSession(token: string, username: string): void {
  writeItem(USERNAME_KEY, toUsername(username));
  setToken(token);
}

export function endPageSession(): void {
  setToken(null);
}

function setToken(token: string | null): void {
  if (token === current) return;
  current = token;
  writeItem(TOKEN_KEY, token);
  for (const listener of listeners) listener();
}

export function subscribeToken(listener: () => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

// Another tab signed in or out.
globalThis.addEventListener?.("storage", (event) => {
  if (event.key !== TOKEN_KEY && event.key !== null) return;
  current = readItem(TOKEN_KEY);
  for (const listener of listeners) listener();
});
