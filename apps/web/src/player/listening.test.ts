import { afterEach, expect, test } from "@rstest/core";
import {
  jump,
  listen,
  type Play,
  startListening,
  stopListening,
  subscribePlays,
} from "@web/player/listening";
import type { PlayerTrack } from "@web/player/queue";

const heard: Play[] = [];
subscribePlays((play) => heard.push(play));
afterEach(() => {
  stopListening();
  heard.length = 0;
});

const track = (seconds: number): PlayerTrack => ({
  id: "track",
  title: "Song",
  artist: "Somebody",
  album: "",
  albumId: "",
  artistId: "",
  durationMs: seconds * 1000,
});

function hear(from: number, to: number) {
  for (let second = from; second <= to; second += 1) listen(second);
}

test("half of a song counts, and its end adds the rest", () => {
  startListening(track(100));
  hear(0, 49);
  expect(heard).toHaveLength(0);
  hear(50, 90);
  expect(heard.map(({ listenedMs }) => listenedMs)).toEqual([50_000]);
  stopListening();
  expect(heard.at(-1)).toMatchObject({ trackId: "track", listenedMs: 90_000 });
  expect(new Set(heard.map(({ id }) => id)).size).toBe(1);
});

test("four minutes of a long recording are enough", () => {
  startListening(track(3600));
  hear(0, 240);
  expect(heard).toHaveLength(1);
});

test("skipping ahead is no listening", () => {
  startListening(track(100));
  hear(0, 10);
  jump();
  hear(80, 100);
  listen(20);
  listen(75);
  stopListening();
  expect(heard).toHaveLength(0);
});
