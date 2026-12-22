// Notices when somebody has listened to a track, for the history of plays.

import type { PlayerTrack } from "@web/player/queue";
import { randomId } from "@web/randomId";

/** One time that somebody listened to a track. */
export type Play = {
  id: string;
  trackId: string;
  /** As they were then, for a track that is deleted later. */
  title: string;
  artist: string;
  /** When it started, in milliseconds since 1970. */
  at: number;
  listenedMs: number;
};

/** A track counts as played after half of it, or after this for a long one. */
const LONG_ENOUGH_MS = 4 * 60_000;

/** The player reports its place several times a second. More between two looks is a jump. */
const JUMP_SECONDS = 10;

let play: Play | undefined;
let neededMs = 0;
/** Where the track was at the last look, in seconds. `undefined` after a jump. */
let position: number | undefined;
const listeners = new Set<(play: Play) => void>();

/** Calls `listener` when a play counts, and again with the final time when it ends. */
export function subscribePlays(listener: (play: Play) => void): () => void {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

function report(): void {
  if (!play || play.listenedMs < neededMs) return;
  for (const listener of listeners) listener({ ...play });
}

export function startListening({ id, title, artist, durationMs }: PlayerTrack): void {
  stopListening();
  play = { id: randomId(), trackId: id, title, artist, at: Date.now(), listenedMs: 0 };
  neededMs = Math.min(durationMs / 2, LONG_ENOUGH_MS);
}

/** The music is now at `seconds`. */
export function listen(seconds: number): void {
  if (!play) return;
  const passed = seconds - (position ?? seconds);
  position = seconds;
  const counted = play.listenedMs >= neededMs;
  if (passed > 0 && passed < JUMP_SECONDS) play.listenedMs += Math.round(passed * 1000);
  if (!counted) report();
}

/** The person jumped to another place, which is no listening. */
export function jump(): void {
  position = undefined;
}

export function pauseListening(): void {
  jump();
  report();
}

export function stopListening(): void {
  pauseListening();
  play = undefined;
}

/** The play that may still grow. */
export function currentPlayId(): string | undefined {
  return play?.id;
}
