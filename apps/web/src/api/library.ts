import {
  type AlbumOrder,
  albumResponseSchema,
  artistResponseSchema,
  detailsResponseSchema,
  editedTracksResponseSchema,
  folderResponseSchema,
  libraryResponseSchema,
  listResponseSchema,
  lyricsResponseSchema,
  lyricsSuggestionResponseSchema,
  mediaTicketResponseSchema,
  releaseSuggestionResponseSchema,
  searchResponseSchema,
  type TagChangesRequest,
  type TrackOrder,
  tagSuggestionResponseSchema,
  trackResponseSchema,
} from "@homebeats/contracts";
import { apiFetch, send, withQuery } from "@web/api/client";

const V1 = "/api/v1";
/** Answers the same from the music that is kept on this device. Native apps only. */
const KEPT = "/device/library";
const track = detailsResponseSchema(trackResponseSchema);
const edited = detailsResponseSchema(editedTracksResponseSchema);

export type Page = { limit: number; offset: number };
export type TrackFilter = {
  search?: string;
  albumId?: string;
  artistId?: string;
  folder?: string;
  /** The end of the file's name, such as `flac`. */
  format?: string;
  order?: TrackOrder;
  /** Only music that is kept on this device. */
  kept?: boolean;
};
export type AlbumFilter = {
  search?: string;
  artistId?: string;
  year?: string;
  order?: AlbumOrder;
  kept?: boolean;
};

/** Where a cover comes from. */
export type ArtworkOf = "tracks" | "albums";

export async function fetchLibrary() {
  return (await apiFetch(`${V1}/library`, detailsResponseSchema(libraryResponseSchema))).data;
}

export async function startScan() {
  await send(`${V1}/library/scan`, { method: "POST" });
}

export function fetchArtists(filter: { search?: string } & Page) {
  return apiFetch(withQuery(`${V1}/artists`, filter), listResponseSchema(artistResponseSchema));
}

export async function fetchArtist(id: string) {
  return (await apiFetch(`${V1}/artists/${id}`, detailsResponseSchema(artistResponseSchema))).data;
}

export function fetchAlbums({ kept, ...filter }: AlbumFilter & Page) {
  return apiFetch(
    withQuery(`${kept ? KEPT : V1}/albums`, filter),
    listResponseSchema(albumResponseSchema)
  );
}

export async function fetchAlbum(id: string) {
  return (await apiFetch(`${V1}/albums/${id}`, detailsResponseSchema(albumResponseSchema))).data;
}

export function fetchTracks({ folder, kept, ...filter }: TrackFilter & Page) {
  const path = withQuery(`${kept ? KEPT : V1}/tracks`, filter);
  // An empty folder is the music folder itself, not "any folder".
  const query = folder === undefined ? "" : `&folder=${encodeURIComponent(folder)}`;
  return apiFetch(`${path}${query}`, listResponseSchema(trackResponseSchema));
}

export async function fetchTrack(id: string) {
  return (await apiFetch(`${V1}/tracks/${id}`, track)).data;
}

export async function fetchFolders(parent: string) {
  const path = withQuery(`${V1}/folders`, { parent });
  return (await apiFetch(path, listResponseSchema(folderResponseSchema))).items;
}

export async function search(query: string, signal?: AbortSignal) {
  const path = withQuery(`${V1}/search`, { query, limit: 20 });
  return (await apiFetch(path, detailsResponseSchema(searchResponseSchema), { signal })).data;
}

export async function deleteTrack(id: string) {
  await send(`${V1}/tracks/${id}`, { method: "DELETE" });
}

export async function uploadTrack(file: File, onProgress: (part: number) => void) {
  const path = withQuery(`${V1}/tracks`, { fileName: file.name });
  const response = await send(path, { method: "POST", body: file, onProgress });
  return { created: response.status === 201, track: track.parse(await response.json()).data };
}

export async function editTracks(trackIds: string[], changes: TagChangesRequest) {
  const json = { trackIds, changes };
  return (await apiFetch(`${V1}/tracks`, edited, { method: "PATCH", json })).data;
}

/** Puts a cover into the files, or takes it out with `null`. */
export async function changeArtwork(of: ArtworkOf, id: string, image: Blob | null) {
  const options = image ? { method: "PUT" as const, body: image } : { method: "DELETE" as const };
  return (await apiFetch(`${V1}/${of}/${id}/artwork`, edited, options)).data;
}

/** The image of a suggested release. */
export async function fetchReleaseArtwork(releaseId: string) {
  return (await send(`${V1}/releases/${releaseId}/artwork`)).blob();
}

export async function fetchLyrics(trackId: string) {
  const schema = detailsResponseSchema(lyricsResponseSchema.nullable());
  return (await apiFetch(`${V1}/tracks/${trackId}/lyrics`, schema)).data;
}

export async function saveLyrics(trackId: string, text: string) {
  const path = `${V1}/tracks/${trackId}/lyrics`;
  if (text.trim() === "") await send(path, { method: "DELETE" });
  else await send(path, { method: "PUT", json: { text } });
}

export async function suggestTags(trackId: string) {
  const path = `${V1}/tracks/${trackId}/tag-suggestions`;
  return (await apiFetch(path, listResponseSchema(tagSuggestionResponseSchema))).items;
}

export async function suggestLyrics(trackId: string) {
  const path = `${V1}/tracks/${trackId}/lyrics-suggestions`;
  return (await apiFetch(path, listResponseSchema(lyricsSuggestionResponseSchema))).items;
}

export async function suggestReleases(albumId: string) {
  const path = `${V1}/albums/${albumId}/release-suggestions`;
  return (await apiFetch(path, listResponseSchema(releaseSuggestionResponseSchema))).items;
}

export async function createTicket() {
  const schema = detailsResponseSchema(mediaTicketResponseSchema);
  return (await apiFetch(`${V1}/media-tickets`, schema, { method: "POST" })).data;
}

/** As much as one request gives: enough for an album, a folder, or an artist. */
export const WHOLE: Page = { limit: 500, offset: 0 };
