import { expect, test } from "@rstest/core";
import { formatLrc, nextUntimed, parseLrc, rewrite, stamp } from "@web/library/lrc";

test("reads times and tags, and writes them back", () => {
  const text = "[ar:Someone]\n[00:01.50]One\n[01:02.03]Two";
  const lrc = parseLrc(text);
  expect(lrc.tags).toEqual(["[ar:Someone]"]);
  expect(lrc.lines).toEqual([
    { startMs: 1500, text: "One" },
    { startMs: 62_030, text: "Two" },
  ]);
  expect(formatLrc(lrc)).toBe(text);
});

test("a line with two times stands twice, in order", () => {
  const { lines } = parseLrc("[00:01.00][00:09.00]Chorus\n[00:05.00]Verse");
  expect(lines.map((line) => line.text)).toEqual(["Chorus", "Verse", "Chorus"]);
});

test("rounding never writes sixty seconds", () => {
  expect(stamp(59_999)).toBe("01:00.00");
  expect(stamp(3_500)).toBe("00:03.50");
});

test("new words keep the times of the lines that stay", () => {
  const { lines } = parseLrc("[00:01.00]One\n[00:02.00]Two\n[00:03.00]Three");
  const changed = rewrite(lines, "One\nNew\nThree");
  expect(changed.map((line) => line.startMs)).toEqual([1000, null, 3000]);
  expect(nextUntimed(changed)).toBe(1);
  expect(nextUntimed(lines)).toBe(-1);
});

test("a repeated line added early leaves the later times alone", () => {
  const { lines } = parseLrc("[00:01.00]One\n[00:02.00]Two\n[00:03.00]Chorus");
  const changed = rewrite(lines, "Chorus\nOne\nTwo\nChorus");
  expect(changed.map((line) => line.startMs)).toEqual([null, 1000, 2000, 3000]);
});

test("an empty text has no lines", () => {
  expect(parseLrc("").lines).toEqual([]);
});
