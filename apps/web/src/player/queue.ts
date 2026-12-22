// The play queue as plain values. Every function returns a new queue.

import { randomId } from "@web/randomId";

/** What the player needs to know about a track. */
export type PlayerTrack = {
  id: string;
  title: string;
  artist: string;
  album: string;
  albumId: string;
  artistId: string;
  durationMs: number;
};

/** One place in the queue. A track can stand in it twice, so places have keys of their own. */
export type QueueItem = { key: string; track: PlayerTrack };

export type Repeat = "off" | "all" | "one";

export type Queue = {
  items: QueueItem[];
  /** The place that plays. `-1` in an empty queue. */
  index: number;
  /** The keys in their order from before shuffling, or `null` while not shuffled. */
  unshuffled: string[] | null;
};

export const EMPTY_QUEUE: Queue = { items: [], index: -1, unshuffled: null };

type Random = () => number;

function items(tracks: PlayerTrack[]): QueueItem[] {
  return tracks.map((track) => ({ key: randomId(), track }));
}

function shuffled<T>(values: T[], random: Random): T[] {
  const result = [...values];
  for (let last = result.length - 1; last > 0; last--) {
    const other = Math.floor(random() * (last + 1));
    [result[last], result[other]] = [result[other] as T, result[last] as T];
  }
  return result;
}

export function current(queue: Queue): QueueItem | undefined {
  return queue.items[queue.index];
}

/** Plays `tracks` from `index`. */
export function startQueue(tracks: PlayerTrack[], index: number): Queue {
  if (tracks.length === 0) return EMPTY_QUEUE;
  return { items: items(tracks), index, unshuffled: null };
}

/** Shuffles everything but the current track, which moves to the front. */
export function shuffle(queue: Queue, random: Random = Math.random): Queue {
  const playing = current(queue);
  if (!playing) return queue;
  const others = queue.items.filter((item) => item !== playing);
  return {
    items: [playing, ...shuffled(others, random)],
    index: 0,
    unshuffled: queue.unshuffled ?? queue.items.map((item) => item.key),
  };
}

/** Back to the order from before. Tracks added since then come last. */
export function unshuffle(queue: Queue): Queue {
  if (!queue.unshuffled) return queue;
  const place = new Map(queue.unshuffled.map((key, index) => [key, index]));
  const placeOf = (item: QueueItem) => place.get(item.key) ?? Number.MAX_SAFE_INTEGER;
  const playing = current(queue);
  const sorted = [...queue.items].sort((left, right) => placeOf(left) - placeOf(right));
  return {
    items: sorted,
    index: playing ? sorted.indexOf(playing) : -1,
    unshuffled: null,
  };
}

/** The next place, or `undefined` at the end. `ended` tells a finished track from a skip. */
export function nextIndex(queue: Queue, repeat: Repeat, ended: boolean): number | undefined {
  if (queue.items.length === 0) return undefined;
  if (ended && repeat === "one") return queue.index;
  if (queue.index + 1 < queue.items.length) return queue.index + 1;
  return repeat === "off" ? undefined : 0;
}

export function previousIndex(queue: Queue, repeat: Repeat): number {
  if (queue.index > 0) return queue.index - 1;
  return repeat === "all" ? queue.items.length - 1 : Math.max(queue.index, 0);
}

export function append(queue: Queue, tracks: PlayerTrack[]): Queue {
  return { ...queue, items: [...queue.items, ...items(tracks)], index: Math.max(queue.index, 0) };
}

/** Adds tracks right behind the current one. */
export function playNext(queue: Queue, tracks: PlayerTrack[]): Queue {
  const place = queue.index + 1;
  const result = [...queue.items];
  result.splice(place, 0, ...items(tracks));
  return { ...queue, items: result, index: Math.max(queue.index, 0) };
}

/** Moves a place to `to`. The current track stays current. */
export function moveItem(queue: Queue, from: number, to: number): Queue {
  const moved = queue.items[from];
  if (!moved || to < 0 || to >= queue.items.length) return queue;
  const playing = current(queue);
  const result = [...queue.items];
  result.splice(from, 1);
  result.splice(to, 0, moved);
  return { ...queue, items: result, index: playing ? result.indexOf(playing) : -1 };
}

/** Takes a place out. Without the current track, the one behind it becomes current. */
export function removeItem(queue: Queue, index: number): Queue {
  const result = queue.items.filter((_, place) => place !== index);
  if (result.length === 0) return EMPTY_QUEUE;
  const place = index < queue.index ? queue.index - 1 : queue.index;
  return { ...queue, items: result, index: Math.min(place, result.length - 1) };
}
