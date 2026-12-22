import type { TagChangesRequest, TagSuggestionResponse, TrackResponse } from "@homebeats/contracts";

/** The tags a form edits, as text. */
export const TAG_FIELDS = [
  { name: "title", label: "Title", numeric: false },
  { name: "artist", label: "Artist", numeric: false },
  { name: "album", label: "Album", numeric: false },
  { name: "albumArtist", label: "Album Artist", numeric: false },
  { name: "genre", label: "Genre", numeric: false },
  { name: "year", label: "Year", numeric: true },
  { name: "trackNumber", label: "Track Number", numeric: true },
  { name: "discNumber", label: "Disc Number", numeric: true },
] as const;

export type TagName = (typeof TAG_FIELDS)[number]["name"];
export type TagValues = Record<TagName, string>;

/** A form's values from a track or a suggestion. */
export function tagValues(source: TrackResponse | TagSuggestionResponse): TagValues {
  const entries = TAG_FIELDS.map(({ name }) => [name, String(source[name] ?? "")]);
  return Object.fromEntries(entries) as TagValues;
}

/** What the server has to change to get from `before` to `after`. An empty field clears its tag. */
export function tagChanges(before: TagValues, after: TagValues): TagChangesRequest {
  const changed = TAG_FIELDS.filter(({ name }) => after[name].trim() !== before[name]);
  const entries = changed.map(({ name, numeric }) => {
    const text = after[name].trim();
    if (text === "") return [name, null];
    return [name, numeric ? Number(text) : text];
  });
  return Object.fromEntries(entries) as TagChangesRequest;
}

/** The names the server gives to files without these tags. */
const UNKNOWN = { artist: "Unknown Artist", album: "Unknown Album" };

export function needsTags({ artist, album }: Pick<TrackResponse, "artist" | "album">): boolean {
  return artist === UNKNOWN.artist || album === UNKNOWN.album;
}
