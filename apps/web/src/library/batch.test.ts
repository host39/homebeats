import type { TrackResponse } from "@homebeats/contracts";
import { expect, test } from "@rstest/core";
import { commonValues } from "@web/library/batch";

const song = (tags: Partial<TrackResponse>) =>
  ({ title: "One", artist: "Someone", genre: "Folk", ...tags }) as TrackResponse;

test("a form starts with what all songs have in common", () => {
  const values = commonValues([song({ year: 2020 }), song({ title: "Two", year: 2020 })]);
  expect(values.artist).toBe("Someone");
  expect(values.year).toBe("2020");
  expect(values.title).toBe("");
  expect(values.album).toBe("");
});
