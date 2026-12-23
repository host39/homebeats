// The player: the queue, what the screens show, and two audio elements, so that the next song can
// load while the last one ends. Components read it with `usePlayer` and call the functions below.

import type { TrackResponse } from "@homebeats/contracts";
import { getToken, subscribeToken } from "@web/auth/token";
import { log } from "@web/logging";
import { applyEqualizer, BANDS, type Equalizer, FLAT, wakeEqualizer } from "@web/player/equalizer";
import { jump, listen, pauseListening, startListening, stopListening } from "@web/player/listening";
import { listenToControls, type Playback, showPlayback } from "@web/player/playback";
import {
  append,
  current,
  EMPTY_QUEUE,
  moveItem,
  nextIndex,
  type PlayerTrack,
  playNext,
  previousIndex,
  type Queue,
  type QueueItem,
  type Repeat,
  removeItem,
  shuffle,
  startQueue,
  unshuffle,
} from "@web/player/queue";
import { artworkUrl, forgetTicket, getTicket, streamUrl } from "@web/player/ticket";
import { getPreferences } from "@web/preferences";
import { randomId } from "@web/randomId";
import { readItem, writeItem } from "@web/storage";
import { useSyncExternalStore } from "react";
import { z } from "zod";

/** A queue that waits while another one plays. */
export type ParkedQueue = { id: string; queue: Queue; position: number };

export type PlayerState = {
  queue: Queue;
  /** Every queue in the order of its making. The entry of the open one is out of date. */
  queues: ParkedQueue[];
  openQueue: string;
  playing: boolean;
  /** Seconds. */
  position: number;
  duration: number;
  volume: number;
  muted: boolean;
  repeat: Repeat;
  equalizer: Equalizer;
  problem: string | null;
};

const STORAGE_KEY = "homebeats.player";
/** Pressing "previous" later than this starts the track again. */
const RESTART_AFTER_SECONDS = 4;
/** How often the position is remembered for the next visit. */
const SAVE_EVERY_MS = 5000;
/** How long before its end a song lets the next one load. */
const PREPARE_SECONDS = 20;
/** How long before its end a song is watched by a timer, as reports of the position are too rare. */
const WATCH_SECONDS = 0.6;
/** What an element takes from the call to the first sound. */
const START_MS = 5;
/** `HTMLMediaElement.HAVE_FUTURE_DATA` */
const CAN_START = 3;

const trackSchema = z.object({
  id: z.string(),
  title: z.string(),
  artist: z.string(),
  album: z.string(),
  albumId: z.string(),
  artistId: z.string(),
  durationMs: z.number(),
});

const queueSchema = z.object({
  items: z.array(z.object({ key: z.string(), track: trackSchema })),
  index: z.number().int(),
  unshuffled: z.array(z.string()).nullable(),
});

const savedSchema = z.object({
  queue: queueSchema,
  queues: z.array(z.object({ id: z.string(), queue: queueSchema, position: z.number() })).min(1),
  openQueue: z.string(),
  position: z.number(),
  volume: z.number().min(0).max(1),
  repeat: z.enum(["off", "all", "one"]),
  equalizer: z.object({
    on: z.boolean(),
    gains: z.array(z.number()).length(BANDS.length),
    boost: z.boolean(),
  }),
});

const INITIAL: PlayerState = {
  queue: EMPTY_QUEUE,
  queues: [{ id: "1", queue: EMPTY_QUEUE, position: 0 }],
  openQueue: "1",
  playing: false,
  position: 0,
  duration: 0,
  volume: 1,
  muted: false,
  repeat: "off",
  equalizer: FLAT,
  problem: null,
};

function restore(): PlayerState {
  try {
    const saved = savedSchema.parse(JSON.parse(readItem(STORAGE_KEY) ?? "null"));
    const duration = (saved.queue.items[saved.queue.index]?.track.durationMs ?? 0) / 1000;
    return { ...INITIAL, ...saved, duration };
  } catch {
    return INITIAL;
  }
}

let state = restore();
/** The element that plays, and the one that loads the next song. */
let audio: HTMLAudioElement | undefined;
let spare: HTMLAudioElement | undefined;
/** The queue key whose file the spare element has. */
let prepared: string | undefined;
let handOverTimer: ReturnType<typeof setTimeout> | undefined;
/** The queue key whose file the audio element has. */
let loaded: string | undefined;
/** The queue key that the history of plays listens to. */
let heard: string | undefined;
/** Counts loads, so that a slow one does not replace a later one. */
let load = 0;
/** The queue key that already got a second try with a new ticket. */
let retried: string | undefined;
let savedAt = 0;
let shown: Playback | undefined;
const listeners = new Set<() => void>();

function save(): void {
  savedAt = Date.now();
  const { queue, queues, openQueue, position, volume, repeat, equalizer } = state;
  const saved = { queue, queues, openQueue, position, volume, repeat, equalizer };
  writeItem(STORAGE_KEY, JSON.stringify(saved));
}

function update(changes: Partial<PlayerState>): void {
  state = { ...state, ...changes };
  // The position changes several times a second.
  const small = Object.keys(changes).every((key) => key === "position");
  if (!small || Date.now() - savedAt > SAVE_EVERY_MS) save();
  if ("queue" in changes || "playing" in changes || "duration" in changes) announce();
  for (const listener of listeners) listener();
}

export function usePlayer<T>(select: (state: PlayerState) => T): T {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => select(state)
  );
}

/** Tells the system what plays, for its own controls. */
function announce(): void {
  if (!audio) return;
  void getTicket().then((ticket) => {
    const { playing, position, duration } = state;
    const track = current(state.queue)?.track;
    if (track)
      shown = { track, artwork: artworkUrl(track.id, ticket), playing, position, duration };
    else if (shown) shown = { ...shown, playing: false };
    if (shown) showPlayback(shown);
  }, noCover);
}

/** Without a ticket the music does not load either, and `play` says so. */
function noCover(): void {}

function createElement(): HTMLAudioElement {
  const created = new Audio();
  created.preload = "auto";
  // Needed for the equalizer when the API has an address of its own.
  created.crossOrigin = "anonymous";
  created.volume = state.volume;
  created.addEventListener("timeupdate", () => {
    if (created !== audio || loaded !== current(state.queue)?.key) return;
    listen(created.currentTime);
    update({ position: created.currentTime });
    approachEnd(created);
  });
  created.addEventListener("durationchange", () => {
    if (created === audio && Number.isFinite(created.duration))
      update({ duration: created.duration });
  });
  created.addEventListener("play", () => created === audio && update({ playing: true }));
  created.addEventListener("pause", () => {
    if (created !== audio) return;
    pauseListening();
    update({ playing: false });
  });
  created.addEventListener("ended", () => created === audio && advance(true));
  created.addEventListener("error", () => void (created === audio && recover()));
  return created;
}

function element(): HTMLAudioElement {
  if (audio) return audio;
  audio = createElement();
  spare = createElement();
  listenToControls({
    play: () => state.playing || togglePlay(),
    pause: () => state.playing && togglePlay(),
    next: skipNext,
    previous: skipPrevious,
    seek,
  });
  applyEqualizer([audio, spare], state.equalizer);
  return audio;
}

/** Loads the next song near the end of this one, and starts it when this one is over. */
function approachEnd(player: HTMLAudioElement): void {
  const left = player.duration - player.currentTime;
  if (!(left < PREPARE_SECONDS) || !getPreferences().gapless) return;
  const next = state.queue.items[nextIndex(state.queue, state.repeat, true) ?? -1];
  if (!next) return;
  if (prepared !== next.key) void prepare(next);
  if (left > WATCH_SECONDS) return;
  clearTimeout(handOverTimer);
  handOverTimer = setTimeout(handOver, left * 1000 - START_MS);
}

async function prepare(item: QueueItem): Promise<void> {
  prepared = item.key;
  // Without a ticket the end of this song brings a second try.
  const ticket = await getTicket().catch(() => undefined);
  if (ticket && spare && prepared === item.key) spare.src = streamUrl(item.track.id, ticket);
}

function forgetPrepared(): void {
  clearTimeout(handOverTimer);
  prepared = undefined;
  if (!spare?.hasAttribute("src")) return;
  spare.removeAttribute("src");
  spare.load();
}

/**
 * Lets the spare element play the next song. When it is not ready, or the queue or the position
 * changed, nothing happens here and the end of the song goes on as usual.
 */
function handOver(): void {
  const index = nextIndex(state.queue, state.repeat, true) ?? -1;
  const item = state.queue.items[index];
  if (!audio || !spare || !item || item.key !== prepared) return;
  if (audio.paused || audio.duration - audio.currentTime > WATCH_SECONDS) return;
  if (spare.readyState < CAN_START) return;
  [audio, spare] = [spare, audio];
  prepared = undefined;
  retried = undefined;
  load += 1;
  const mine = load;
  loaded = item.key;
  heard = item.key;
  startListening(item.track);
  audio.play().catch((error: unknown) => {
    if (mine !== load) return;
    // Some browsers only let the element play that the person started.
    if (error instanceof DOMException && error.name === "NotAllowedError") {
      [audio, spare] = [spare, audio];
      void play();
    } else fail(error);
  });
  const duration = item.track.durationMs / 1000;
  update({ queue: { ...state.queue, index }, position: 0, duration, problem: null });
}

function fail(error: unknown): void {
  // A newer load or a pause ended this one.
  if (error instanceof DOMException && error.name === "AbortError") return;
  const blocked = error instanceof DOMException && error.name === "NotAllowedError";
  const problem = blocked ? "Press play to start the music." : "This track cannot be played.";
  update({ playing: false, problem });
}

/** Loads the current track and plays it. */
async function play(position = 0): Promise<void> {
  const item = current(state.queue);
  const player = element();
  forgetPrepared();
  load += 1;
  const mine = load;
  if (!item) {
    loaded = undefined;
    heard = undefined;
    stopListening();
    player.pause();
    player.removeAttribute("src");
    update({ playing: false, position: 0, duration: 0 });
    return;
  }
  update({ position, duration: item.track.durationMs / 1000, problem: null, playing: true });
  try {
    const ticket = await getTicket();
    if (mine !== load) return;
    loaded = item.key;
    // A second try goes on with the same play.
    if (heard === item.key && position > 0) jump();
    else startListening(item.track);
    heard = item.key;
    player.src = streamUrl(item.track.id, ticket);
    if (position > 0) player.currentTime = position;
    wakeEqualizer();
    await player.play();
  } catch (error) {
    if (mine === load) fail(error);
  }
}

/** The ticket may have ended while the player was paused: tries once more with a new one. */
async function recover(): Promise<void> {
  const item = current(state.queue);
  if (!item || loaded !== item.key) return;
  if (retried === item.key) {
    log("warn", "web.player.track.failed", { trackId: item.track.id });
    update({ playing: false, problem: "This track cannot be played." });
    return;
  }
  retried = item.key;
  forgetTicket();
  await play(state.position);
}

function goTo(index: number): void {
  retried = undefined;
  update({ queue: { ...state.queue, index } });
  void play();
}

function advance(ended: boolean): void {
  const next = nextIndex(state.queue, state.repeat, ended);
  if (next !== undefined) goTo(next);
  else if (ended) update({ playing: false, position: 0 });
}

export function toPlayerTrack(track: TrackResponse): PlayerTrack {
  const { id, title, artist, album, albumId, artistId, durationMs } = track;
  return { id, title, artist, album, albumId, artistId, durationMs };
}

export function playTracks(tracks: TrackResponse[], index = 0): void {
  retried = undefined;
  update({ queue: startQueue(tracks.map(toPlayerTrack), index) });
  void play();
}

export function shuffleTracks(tracks: TrackResponse[]): void {
  const first = Math.floor(Math.random() * tracks.length);
  retried = undefined;
  update({ queue: shuffle(startQueue(tracks.map(toPlayerTrack), first)) });
  void play();
}

export function enqueue(tracks: TrackResponse[], where: "next" | "last"): void {
  const added = tracks.map(toPlayerTrack);
  const wasEmpty = state.queue.items.length === 0;
  update({ queue: (where === "next" ? playNext : append)(state.queue, added) });
  if (wasEmpty) void play();
}

export function togglePlay(): void {
  const player = element();
  const item = current(state.queue);
  if (!item) return;
  if (state.playing) {
    // Also ends a load that has not started to play.
    load += 1;
    player.pause();
    update({ playing: false });
  } else if (loaded === item.key && !player.error && !player.ended) {
    wakeEqualizer();
    player.play().catch(fail);
  } else {
    retried = undefined;
    void play(state.position);
  }
}

export function skipNext(): void {
  advance(false);
}

export function skipPrevious(): void {
  if (state.position > RESTART_AFTER_SECONDS) seek(0);
  else goTo(previousIndex(state.queue, state.repeat));
}

export function seek(seconds: number): void {
  const position = Math.min(Math.max(seconds, 0), state.duration);
  jump();
  if (loaded === current(state.queue)?.key) element().currentTime = position;
  update({ position });
  announce();
}

export function seekBy(seconds: number): void {
  seek(state.position + seconds);
}

export function setVolume(volume: number): void {
  const player = element();
  for (const one of [player, spare]) {
    if (!one) continue;
    one.volume = volume;
    one.muted = false;
  }
  update({ volume, muted: false });
}

export function toggleMute(): void {
  const player = element();
  const muted = !player.muted;
  player.muted = muted;
  if (spare) spare.muted = muted;
  update({ muted });
}

export function toggleShuffle(): void {
  const { queue } = state;
  update({ queue: queue.unshuffled ? unshuffle(queue) : shuffle(queue) });
}

export function cycleRepeat(): void {
  const next = { off: "all", all: "one", one: "off" } as const;
  update({ repeat: next[state.repeat] });
}

export function setEqualizer(equalizer: Equalizer): void {
  applyEqualizer(
    [element(), spare].filter((one) => one !== undefined),
    equalizer
  );
  update({ equalizer });
}

export function playQueueItem(index: number): void {
  goTo(index);
}

export function moveQueueItem(from: number, to: number): void {
  update({ queue: moveItem(state.queue, from, to) });
}

export function removeQueueItem(index: number): void {
  const wasCurrent = index === state.queue.index;
  const { playing } = state;
  update({ queue: removeItem(state.queue, index) });
  if (!wasCurrent) return;
  if (playing || state.queue.items.length === 0) void play();
  else update({ position: 0, duration: (current(state.queue)?.track.durationMs ?? 0) / 1000 });
}

/** Empties the open queue. */
export function clearQueue(): void {
  update({ queue: EMPTY_QUEUE });
  void play();
}

/** All queues, with the open one as it is now. */
function parked(): ParkedQueue[] {
  const { queue, queues, openQueue, position } = state;
  return queues.map((entry) => (entry.id === openQueue ? { ...entry, queue, position } : entry));
}

function open(queues: ParkedQueue[], { id, queue, position }: ParkedQueue): void {
  const { playing } = state;
  // Also ends a load that has not started to play.
  load += 1;
  element().pause();
  retried = undefined;
  const duration = (current(queue)?.track.durationMs ?? 0) / 1000;
  update({ queues, openQueue: id, queue, position, duration, playing: false, problem: null });
  if (playing && queue.items.length > 0) void play(position);
}

/** Opens another queue where it was left. It plays on when music is playing. */
export function switchQueue(id: string): void {
  const queues = parked();
  const next = queues.find((entry) => entry.id === id);
  if (next && id !== state.openQueue) open(queues, next);
}

export function addQueue(): void {
  const added = { id: randomId(), queue: EMPTY_QUEUE, position: 0 };
  open([...parked(), added], added);
}

/** Closes the open queue and goes to its neighbour. The last one is only emptied. */
export function closeQueue(): void {
  const queues = parked();
  const at = queues.findIndex((entry) => entry.id === state.openQueue);
  const left = queues.filter((_, index) => index !== at);
  const next = left[Math.max(at - 1, 0)];
  if (next) open(left, next);
  else clearQueue();
}

// The music and the queue belong to the account that signed out.
subscribeToken(() => {
  if (getToken() !== null) return;
  update({ queues: INITIAL.queues, openQueue: INITIAL.openQueue });
  clearQueue();
});
