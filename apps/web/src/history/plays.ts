// What the history shows, calculated on this device from the plays.

import type { Play } from "@web/player/listening";
import { z } from "zod";

export const playSchema = z.object({
  id: z.string(),
  trackId: z.string(),
  title: z.string(),
  artist: z.string(),
  at: z.number(),
  listenedMs: z.number(),
}) satisfies z.ZodType<Play>;

export type Song = {
  trackId: string;
  title: string;
  artist: string;
  count: number;
  /** When it was played last. */
  at: number;
};

/** Every play once, the newest first. Of two versions the one that was listened to longer wins. */
export function merge(plays: Iterable<Play>): Play[] {
  const byId = new Map<string, Play>();
  for (const play of plays) {
    const known = byId.get(play.id);
    if (!known || known.listenedMs < play.listenedMs) byId.set(play.id, play);
  }
  return [...byId.values()].sort((one, other) => other.at - one.at);
}

/** The songs of `plays`, the most played first. `plays` starts with the newest. */
export function mostPlayed(plays: Play[]): Song[] {
  const songs = new Map<string, Song>();
  for (const { trackId, title, artist, at } of plays) {
    const song = songs.get(trackId);
    if (song) song.count += 1;
    else songs.set(trackId, { trackId, title, artist, count: 1, at });
  }
  return [...songs.values()].sort((one, other) => other.count - one.count || other.at - one.at);
}

/** What was played on this day in earlier years. */
export function onThisDay(plays: Play[], today: Date): Play[] {
  return plays.filter(({ at }) => {
    const then = new Date(at);
    return (
      then.getMonth() === today.getMonth() &&
      then.getDate() === today.getDate() &&
      then.getFullYear() < today.getFullYear()
    );
  });
}
