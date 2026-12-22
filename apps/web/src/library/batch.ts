// Changes to many songs: one after another, so that each has a result of its own.

import type { TagChangesRequest, TrackResponse } from "@homebeats/contracts";
import { describe } from "@web/api/client";
import { editTracks, fetchLyrics, saveLyrics, suggestLyrics } from "@web/api/library";
import { TAG_FIELDS, type TagName, type TagValues, tagValues } from "@web/library/tags";

/** A title and a track number belong to one song only. */
export const SHARED_FIELDS = TAG_FIELDS.filter(
  ({ name }) => name !== "title" && name !== "trackNumber"
);

/** What a form starts with: the value all songs have in common, or an empty text. */
export function commonValues(tracks: TrackResponse[]): TagValues {
  const [first, ...others] = tracks.map(tagValues);
  if (!first) return {} as TagValues;
  const common = Object.entries(first).map(([name, value]) => [
    name,
    others.every((values) => values[name as TagName] === value) ? value : "",
  ]);
  return Object.fromEntries(common) as TagValues;
}

export type LyricsResult = "has" | "found" | "none";
export type Result =
  | { status: "running" }
  | { status: "done"; track: TrackResponse; lyrics?: LyricsResult }
  | { status: "failed"; problem: string };

/** Lyrics of another version of the song do not fit its length. */
const LENGTH_MARGIN_MS = 3000;

async function addLyrics(track: TrackResponse): Promise<LyricsResult> {
  if (await fetchLyrics(track.id)) return "has";
  const fits = (await suggestLyrics(track.id)).filter(
    ({ durationMs }) =>
      durationMs === null || Math.abs(durationMs - track.durationMs) <= LENGTH_MARGIN_MS
  );
  const best = fits.find(({ lyrics }) => lyrics.synced) ?? fits[0];
  if (!best) return "none";
  await saveLyrics(track.id, best.lyrics.text);
  return "found";
}

export async function editOne(
  track: TrackResponse,
  changes: TagChangesRequest,
  withLyrics: boolean
): Promise<Result> {
  try {
    let edited = track;
    if (Object.keys(changes).length > 0) {
      const { tracks, failed } = await editTracks([track.id], changes);
      if (failed[0]) return { status: "failed", problem: failed[0].message };
      edited = tracks[0] ?? track;
    }
    if (!withLyrics) return { status: "done", track: edited };
    return { status: "done", track: edited, lyrics: await addLyrics(edited) };
  } catch (error) {
    return { status: "failed", problem: describe(error) };
  }
}
