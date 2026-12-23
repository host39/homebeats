// Dialogs that open from more than one place: the menu, a screen, the player, or a key.

import { useSyncExternalStore } from "react";

export type OpenDialog =
  | { name: "add" }
  | { name: "shortcuts" }
  | { name: "newPlaylist" }
  | { name: "playlist" | "edit" | "info" | "send"; trackId: string };

let opened: OpenDialog | null = null;
const listeners = new Set<() => void>();

function set(next: OpenDialog | null): void {
  opened = next;
  for (const listener of listeners) listener();
}

export function openDialog(dialog: OpenDialog): void {
  set(dialog);
}

export function closeDialog(): void {
  set(null);
}

export function useOpenDialog(): OpenDialog | null {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => opened
  );
}
