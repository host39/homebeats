// How the app looks and behaves on this device.

import { readItem, writeItem } from "@web/storage";
import { useSyncExternalStore } from "react";
import { z } from "zod";

export const THEMES = ["light", "dark", "system"] as const;
export const ACCENTS = ["ember", "blue", "green", "ink", "plum"] as const;
export const TABS = [
  "queue",
  "playing",
  "playlists",
  "albums",
  "artists",
  "folders",
  "songs",
] as const;
export type TabName = (typeof TABS)[number];

const STORAGE_KEY = "homebeats.preferences";

const schema = z.object({
  theme: z.enum(THEMES),
  accent: z.enum(ACCENTS),
  /** Colours the player from the cover. */
  tint: z.boolean(),
  openOn: z.enum(TABS),
  /** All tabs in their order. */
  tabs: z.array(z.enum(TABS)).length(TABS.length),
  hiddenTabs: z.array(z.enum(TABS)),
  lyricsFont: z.enum(["serif", "sans"]),
  /** Shows lyrics with times as plain text, without following the music. */
  plainLyrics: z.boolean(),
  /** Keeps the screen on while lyrics show. */
  keepAwake: z.boolean(),
  showLyrics: z.boolean(),
  /** Starts the next song without a pause. */
  gapless: z.boolean(),
  /** Remembers what plays on this device. */
  keepHistory: z.boolean(),
});

export type Preferences = z.infer<typeof schema>;

const DEFAULTS: Preferences = {
  theme: "system",
  accent: "ember",
  tint: true,
  openOn: "playing",
  tabs: [...TABS],
  hiddenTabs: [],
  lyricsFont: "serif",
  plainLyrics: false,
  keepAwake: true,
  showLyrics: true,
  gapless: true,
  keepHistory: true,
};

function restore(): Preferences {
  try {
    return schema.parse(JSON.parse(readItem(STORAGE_KEY) ?? "null"));
  } catch {
    return DEFAULTS;
  }
}

let preferences = restore();
const listeners = new Set<() => void>();

export function applyPreferences(): void {
  const { dataset } = document.documentElement;
  dataset.theme = preferences.theme;
  dataset.accent = preferences.accent;
}

export function setPreferences(changes: Partial<Preferences>): void {
  preferences = { ...preferences, ...changes };
  writeItem(STORAGE_KEY, JSON.stringify(preferences));
  applyPreferences();
  for (const listener of listeners) listener();
}

export function getPreferences(): Preferences {
  return preferences;
}

export function usePreferences(): Preferences {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => preferences
  );
}
