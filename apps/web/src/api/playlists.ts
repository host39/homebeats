import {
  detailsResponseSchema,
  importedPlaylistResponseSchema,
  listResponseSchema,
  playlistEntryResponseSchema,
  playlistResponseSchema,
} from "@homebeats/contracts";
import { apiFetch, send, withQuery } from "@web/api/client";

const PLAYLISTS = "/api/v1/playlists";
const playlist = detailsResponseSchema(playlistResponseSchema);

export async function fetchPlaylists() {
  return (await apiFetch(PLAYLISTS, listResponseSchema(playlistResponseSchema))).items;
}

export async function fetchPlaylist(id: string) {
  return (await apiFetch(`${PLAYLISTS}/${id}`, playlist)).data;
}

export async function fetchEntries(id: string) {
  const schema = listResponseSchema(playlistEntryResponseSchema);
  return (await apiFetch(`${PLAYLISTS}/${id}/entries`, schema)).items;
}

export async function createPlaylist(name: string, trackIds: string[] = []) {
  return (await apiFetch(PLAYLISTS, playlist, { method: "POST", json: { name, trackIds } })).data;
}

export async function renamePlaylist(id: string, name: string) {
  await send(`${PLAYLISTS}/${id}`, { method: "PATCH", json: { name } });
}

export async function deletePlaylist(id: string) {
  await send(`${PLAYLISTS}/${id}`, { method: "DELETE" });
}

export async function addToPlaylist(id: string, trackIds: string[]) {
  await send(`${PLAYLISTS}/${id}/entries`, { method: "POST", json: { trackIds } });
}

export async function removeEntry(id: string, entryId: string) {
  await send(`${PLAYLISTS}/${id}/entries/${entryId}`, { method: "DELETE" });
}

/** Moves an entry in front of another, or to the end with `null`. */
export async function moveEntry(id: string, entryId: string, beforeEntryId: string | null) {
  await send(`${PLAYLISTS}/${id}/entries/${entryId}`, { method: "PATCH", json: { beforeEntryId } });
}

export async function importPlaylist(file: File) {
  const path = withQuery(`${PLAYLISTS}/import`, { name: file.name.replace(/\.m3u8?$/i, "") });
  const schema = detailsResponseSchema(importedPlaylistResponseSchema);
  return (await apiFetch(path, schema, { method: "POST", body: file })).data;
}

/** The playlist as an M3U file. */
export async function exportPlaylist(id: string) {
  return (await send(`${PLAYLISTS}/${id}/m3u`)).blob();
}
