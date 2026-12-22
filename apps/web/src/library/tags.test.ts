import { expect, test } from "@rstest/core";
import { type TagValues, tagChanges } from "@web/library/tags";

const BEFORE: TagValues = {
  title: "Song",
  artist: "Artist",
  album: "Album",
  albumArtist: "",
  genre: "Rock",
  year: "1999",
  trackNumber: "",
  discNumber: "",
};

test("sends only what changed, numbers as numbers, and null for a cleared tag", () => {
  expect(tagChanges(BEFORE, { ...BEFORE })).toEqual({});
  const after = { ...BEFORE, title: " New ", genre: " ", year: "2001", trackNumber: "3" };
  expect(tagChanges(BEFORE, after)).toEqual({
    title: "New",
    genre: null,
    year: 2001,
    trackNumber: 3,
  });
});
