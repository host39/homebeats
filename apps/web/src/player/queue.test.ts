import { expect, test } from "@rstest/core";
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
  removeItem,
  shuffle,
  startQueue,
  unshuffle,
} from "@web/player/queue";

function track(id: string): PlayerTrack {
  return { id, title: id, artist: "", album: "", albumId: "", artistId: "", durationMs: 1 };
}

const ids = (queue: Queue) => queue.items.map((item) => item.track.id).join("");
const playing = (queue: Queue) => current(queue)?.track.id;
const queue = (text: string, index: number) => startQueue([...text].map(track), index);

test("shuffling keeps the current track and goes back to the old order", () => {
  const mixed = shuffle(queue("abcde", 2), () => 0);
  expect(playing(mixed)).toBe("c");
  expect(mixed.index).toBe(0);
  expect(ids(mixed)).not.toBe("cabde");
  const more = append(mixed, [track("f")]);
  const back = unshuffle(more);
  expect(ids(back)).toBe("abcdef");
  expect(playing(back)).toBe("c");
});

test("repeat decides what follows the last track", () => {
  const last = queue("ab", 1);
  expect(nextIndex(last, "off", true)).toBeUndefined();
  expect(nextIndex(last, "all", true)).toBe(0);
  expect(nextIndex(last, "one", true)).toBe(1);
  // Skipping leaves a repeated track.
  expect(nextIndex(queue("ab", 0), "one", false)).toBe(1);
  expect(previousIndex(queue("ab", 0), "off")).toBe(0);
  expect(previousIndex(queue("ab", 0), "all")).toBe(1);
  expect(nextIndex(EMPTY_QUEUE, "all", true)).toBeUndefined();
});

test("edits keep the current track current", () => {
  const start = queue("abc", 1);
  expect(ids(playNext(start, [track("x")]))).toBe("abxc");
  expect(playing(moveItem(start, 0, 2))).toBe("b");
  expect(ids(moveItem(start, 0, 2))).toBe("bca");
  expect(playing(removeItem(start, 0))).toBe("b");
  expect(playing(removeItem(start, 1))).toBe("c");
  expect(playing(removeItem(queue("abc", 2), 2))).toBe("b");
  expect(playing(append(EMPTY_QUEUE, [track("a")]))).toBe("a");
});
