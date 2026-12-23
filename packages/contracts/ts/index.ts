// Zod schemas for the API contracts. The Rust structs in `packages/contracts/src/` are the source
// of truth: `make contracts` regenerates the types in `ts/generated/`, and each schema below must
// satisfy its generated type, so drift fails `pnpm type-check`.

import type { AlbumResponse } from "@contracts/generated/AlbumResponse";
import type { ArtistResponse } from "@contracts/generated/ArtistResponse";
import type { ChangesResponse } from "@contracts/generated/ChangesResponse";
import type { ChapterResponse } from "@contracts/generated/ChapterResponse";
import type { ChapterVersionResponse } from "@contracts/generated/ChapterVersionResponse";
import type { DeviceKeyResponse } from "@contracts/generated/DeviceKeyResponse";
import type { DeviceResponse } from "@contracts/generated/DeviceResponse";
import type { Downloads } from "@contracts/generated/Downloads";
import type { EditedTracksResponse } from "@contracts/generated/EditedTracksResponse";
import type { ErrorResponse } from "@contracts/generated/ErrorResponse";
import type { FailedEditResponse } from "@contracts/generated/FailedEditResponse";
import type { FolderResponse } from "@contracts/generated/FolderResponse";
import type { GenreResponse } from "@contracts/generated/GenreResponse";
import type { HealthResponse } from "@contracts/generated/HealthResponse";
import type { ImportedPlaylistResponse } from "@contracts/generated/ImportedPlaylistResponse";
import type { ImportItemResponse } from "@contracts/generated/ImportItemResponse";
import type { ImportResponse } from "@contracts/generated/ImportResponse";
import type { LibraryResponse } from "@contracts/generated/LibraryResponse";
import type { LyricLineResponse } from "@contracts/generated/LyricLineResponse";
import type { LyricsMatchResponse } from "@contracts/generated/LyricsMatchResponse";
import type { LyricsResponse } from "@contracts/generated/LyricsResponse";
import type { LyricsSuggestionResponse } from "@contracts/generated/LyricsSuggestionResponse";
import type { MediaTicketResponse } from "@contracts/generated/MediaTicketResponse";
import type { NewPlayerPasswordResponse } from "@contracts/generated/NewPlayerPasswordResponse";
import type { PlayerPasswordResponse } from "@contracts/generated/PlayerPasswordResponse";
import type { PlaylistEntryResponse } from "@contracts/generated/PlaylistEntryResponse";
import type { PlaylistResponse } from "@contracts/generated/PlaylistResponse";
import type { ReadyResponse } from "@contracts/generated/ReadyResponse";
import type { ReleaseSuggestionResponse } from "@contracts/generated/ReleaseSuggestionResponse";
import type { SavedFileResponse } from "@contracts/generated/SavedFileResponse";
import type { ScanResponse } from "@contracts/generated/ScanResponse";
import type { SearchResponse } from "@contracts/generated/SearchResponse";
import type { Selection } from "@contracts/generated/Selection";
import type { SharedMusicResponse } from "@contracts/generated/SharedMusicResponse";
import type { SharedTrackResponse } from "@contracts/generated/SharedTrackResponse";
import type { ShareResponse } from "@contracts/generated/ShareResponse";
import type { SyncResponse } from "@contracts/generated/SyncResponse";
import type { TagSuggestionResponse } from "@contracts/generated/TagSuggestionResponse";
import type { TrackResponse } from "@contracts/generated/TrackResponse";
import { z } from "zod";

export type { AddPlaylistTracksRequest } from "@contracts/generated/AddPlaylistTracksRequest";
export type { AlbumOrder } from "@contracts/generated/AlbumOrder";
export type { AlbumResponse } from "@contracts/generated/AlbumResponse";
export type { ArtistResponse } from "@contracts/generated/ArtistResponse";
export type { ChangesResponse } from "@contracts/generated/ChangesResponse";
export type { CreatePlaylistRequest } from "@contracts/generated/CreatePlaylistRequest";
export type { CreateShareRequest } from "@contracts/generated/CreateShareRequest";
export type { DetailsResponse } from "@contracts/generated/DetailsResponse";
export type { DeviceKeyResponse } from "@contracts/generated/DeviceKeyResponse";
export type { DeviceResponse } from "@contracts/generated/DeviceResponse";
export type { Downloads } from "@contracts/generated/Downloads";
export type { EditedTracksResponse } from "@contracts/generated/EditedTracksResponse";
export type { EditTracksRequest } from "@contracts/generated/EditTracksRequest";
export type { ErrorResponse } from "@contracts/generated/ErrorResponse";
export type { FailedEditResponse } from "@contracts/generated/FailedEditResponse";
export type { FolderResponse } from "@contracts/generated/FolderResponse";
export type { GenreResponse } from "@contracts/generated/GenreResponse";
export type { HealthResponse } from "@contracts/generated/HealthResponse";
export type { ImportedPlaylistResponse } from "@contracts/generated/ImportedPlaylistResponse";
export type { ImportItemResponse } from "@contracts/generated/ImportItemResponse";
export type { ImportItemStatus } from "@contracts/generated/ImportItemStatus";
export type { ImportResponse } from "@contracts/generated/ImportResponse";
export type { ImportStatus } from "@contracts/generated/ImportStatus";
export type { KeepDeviceKeyRequest } from "@contracts/generated/KeepDeviceKeyRequest";
export type { LibraryResponse } from "@contracts/generated/LibraryResponse";
export type { ListResponse } from "@contracts/generated/ListResponse";
export type { LyricLineResponse } from "@contracts/generated/LyricLineResponse";
export type { LyricsMatchResponse } from "@contracts/generated/LyricsMatchResponse";
export type { LyricsResponse } from "@contracts/generated/LyricsResponse";
export type { LyricsSuggestionResponse } from "@contracts/generated/LyricsSuggestionResponse";
export type { MediaTicketResponse } from "@contracts/generated/MediaTicketResponse";
export type { MovePlaylistEntryRequest } from "@contracts/generated/MovePlaylistEntryRequest";
export type { NewPlayerPasswordResponse } from "@contracts/generated/NewPlayerPasswordResponse";
export type { PlayerPasswordResponse } from "@contracts/generated/PlayerPasswordResponse";
export type { PlaylistEntryResponse } from "@contracts/generated/PlaylistEntryResponse";
export type { PlaylistResponse } from "@contracts/generated/PlaylistResponse";
export type { ReadyResponse } from "@contracts/generated/ReadyResponse";
export type { ReleaseSuggestionResponse } from "@contracts/generated/ReleaseSuggestionResponse";
export type { RenamePlaylistRequest } from "@contracts/generated/RenamePlaylistRequest";
export type { SaveChapterRequest } from "@contracts/generated/SaveChapterRequest";
export type { SaveLyricsRequest } from "@contracts/generated/SaveLyricsRequest";
export type { ScanResponse } from "@contracts/generated/ScanResponse";
export type { SearchResponse } from "@contracts/generated/SearchResponse";
export type { Selection } from "@contracts/generated/Selection";
export type { SharedMusicResponse } from "@contracts/generated/SharedMusicResponse";
export type { SharedTrackResponse } from "@contracts/generated/SharedTrackResponse";
export type { ShareKind } from "@contracts/generated/ShareKind";
export type { ShareResponse } from "@contracts/generated/ShareResponse";
export type { StartImportRequest } from "@contracts/generated/StartImportRequest";
export type { TagChangesRequest } from "@contracts/generated/TagChangesRequest";
export type { TagSuggestionResponse } from "@contracts/generated/TagSuggestionResponse";
export type { TrackOrder } from "@contracts/generated/TrackOrder";
export type { TrackResponse } from "@contracts/generated/TrackResponse";

export const REQUEST_ID_HEADER = "X-Request-Id";

export const healthResponseSchema = z.object({
  status: z.string(),
}) satisfies z.ZodType<HealthResponse>;

export const readyResponseSchema = z.object({
  status: z.string(),
  database: z.string(),
}) satisfies z.ZodType<ReadyResponse>;

export const errorResponseSchema = z.object({
  error: z.string(),
  code: z.string().optional(),
  field: z.string().optional(),
  details: z.record(z.string(), z.json()).optional(),
  requestId: z.string().optional(),
}) satisfies z.ZodType<ErrorResponse>;

const count = z.number().int().nonnegative();

export const scanResponseSchema = z.object({
  running: z.boolean(),
  finishedAt: z.string().nullable(),
  problem: z.string().nullable(),
  added: count,
  updated: count,
  moved: count,
  missing: count,
  unreadable: count,
}) satisfies z.ZodType<ScanResponse>;

export const libraryResponseSchema = z.object({
  artistCount: count,
  albumCount: count,
  trackCount: count,
  durationMs: count,
  size: count,
  years: z.array(z.number().int()),
  formats: z.array(z.string()),
  scan: scanResponseSchema,
  importsAvailable: z.boolean(),
}) satisfies z.ZodType<LibraryResponse>;

export const artistResponseSchema = z.object({
  id: z.string(),
  name: z.string(),
  albumCount: count,
  trackCount: count,
}) satisfies z.ZodType<ArtistResponse>;

export const albumResponseSchema = z.object({
  id: z.string(),
  artistId: z.string(),
  title: z.string(),
  artist: z.string(),
  genre: z.string().nullable(),
  year: z.number().int().nullable(),
  trackCount: count,
  durationMs: count,
  addedAt: z.string(),
}) satisfies z.ZodType<AlbumResponse>;

export const trackResponseSchema = z.object({
  id: z.string(),
  albumId: z.string(),
  artistId: z.string(),
  title: z.string(),
  artist: z.string(),
  album: z.string(),
  albumArtist: z.string(),
  genre: z.string().nullable(),
  year: z.number().int().nullable(),
  trackNumber: count.nullable(),
  discNumber: count.nullable(),
  durationMs: count,
  contentType: z.string(),
  bitrateKbps: count.nullable(),
  sampleRate: count.nullable(),
  channels: count.nullable(),
  bitDepth: count.nullable(),
  size: count,
  path: z.string(),
  addedAt: z.string(),
  modifiedAt: z.string(),
  changeable: z.boolean(),
}) satisfies z.ZodType<TrackResponse>;

export const changesResponseSchema = z.object({
  tracks: z.array(trackResponseSchema),
  removed: z.array(z.string()),
  cursor: z.string(),
  more: z.boolean(),
  fromStart: z.boolean(),
}) satisfies z.ZodType<ChangesResponse>;

export const genreResponseSchema = z.object({
  name: z.string(),
  albumCount: count,
  trackCount: count,
}) satisfies z.ZodType<GenreResponse>;

export const folderResponseSchema = z.object({
  name: z.string(),
  path: z.string(),
  trackCount: count,
}) satisfies z.ZodType<FolderResponse>;

const lyricsMatchResponseSchema = z.object({
  track: trackResponseSchema,
  line: z.string(),
}) satisfies z.ZodType<LyricsMatchResponse>;

export const searchResponseSchema = z.object({
  artists: z.array(artistResponseSchema),
  albums: z.array(albumResponseSchema),
  tracks: z.array(trackResponseSchema),
  folders: z.array(folderResponseSchema),
  lyrics: z.array(lyricsMatchResponseSchema),
}) satisfies z.ZodType<SearchResponse>;

export const mediaTicketResponseSchema = z.object({
  ticket: z.string(),
  expiresAt: z.string(),
}) satisfies z.ZodType<MediaTicketResponse>;

export const lyricLineResponseSchema = z.object({
  startMs: count.nullable(),
  text: z.string(),
}) satisfies z.ZodType<LyricLineResponse>;

export const lyricsResponseSchema = z.object({
  synced: z.boolean(),
  lines: z.array(lyricLineResponseSchema),
  text: z.string(),
}) satisfies z.ZodType<LyricsResponse>;

export const failedEditResponseSchema = z.object({
  trackId: z.string(),
  message: z.string(),
}) satisfies z.ZodType<FailedEditResponse>;

export const editedTracksResponseSchema = z.object({
  tracks: z.array(trackResponseSchema),
  failed: z.array(failedEditResponseSchema),
}) satisfies z.ZodType<EditedTracksResponse>;

export const tagSuggestionResponseSchema = z.object({
  title: z.string().nullable(),
  artist: z.string().nullable(),
  album: z.string().nullable(),
  albumArtist: z.string().nullable(),
  genre: z.string().nullable(),
  year: count.nullable(),
  trackNumber: count.nullable(),
  discNumber: count.nullable(),
  compilation: z.boolean(),
  durationMs: count.nullable(),
  releaseId: z.string(),
}) satisfies z.ZodType<TagSuggestionResponse>;

export const releaseSuggestionResponseSchema = z.object({
  id: z.string(),
  title: z.string(),
  artist: z.string(),
  year: count.nullable(),
}) satisfies z.ZodType<ReleaseSuggestionResponse>;

export const lyricsSuggestionResponseSchema = z.object({
  title: z.string(),
  artist: z.string(),
  album: z.string().nullable(),
  durationMs: count.nullable(),
  lyrics: lyricsResponseSchema,
}) satisfies z.ZodType<LyricsSuggestionResponse>;

export const importItemResponseSchema = z.object({
  title: z.string().nullable(),
  status: z.enum(["added", "known", "failed"]),
  trackId: z.string().nullable(),
  problem: z.string().nullable(),
}) satisfies z.ZodType<ImportItemResponse>;

export const importResponseSchema = z.object({
  id: z.string(),
  address: z.string(),
  wholeList: z.boolean(),
  status: z.enum(["waiting", "running", "done", "failed", "canceled"]),
  items: z.array(importItemResponseSchema),
  problem: z.string().nullable(),
  createdAt: z.string(),
}) satisfies z.ZodType<ImportResponse>;

export const playlistResponseSchema = z.object({
  id: z.string(),
  name: z.string(),
  revision: count,
  trackCount: count,
  durationMs: count,
  createdAt: z.string(),
  updatedAt: z.string(),
}) satisfies z.ZodType<PlaylistResponse>;

export const playlistEntryResponseSchema = z.object({
  id: z.string(),
  track: trackResponseSchema,
}) satisfies z.ZodType<PlaylistEntryResponse>;

export const importedPlaylistResponseSchema = z.object({
  playlist: playlistResponseSchema,
  unmatched: z.array(z.string()),
}) satisfies z.ZodType<ImportedPlaylistResponse>;

export const playerPasswordResponseSchema = z.object({
  username: z.string(),
  createdAt: z.string(),
}) satisfies z.ZodType<PlayerPasswordResponse>;

export const newPlayerPasswordResponseSchema = playerPasswordResponseSchema.extend({
  password: z.string(),
}) satisfies z.ZodType<NewPlayerPasswordResponse>;

/** `{ items, total }` list envelope around `item`. */
export function listResponseSchema<T extends z.ZodType>(item: T) {
  return z.object({
    items: z.array(item),
    total: z.number().int().nonnegative(),
  });
}

/** `{ data }` details envelope around `data`. Pass `schema.nullable()` when absence is valid. */
export function detailsResponseSchema<T extends z.ZodType>(data: T) {
  return z.object({ data });
}

const shareKindSchema = z.enum(["track", "album", "playlist"]);

export const shareResponseSchema = z.object({
  id: z.string(),
  kind: shareKindSchema,
  subjectId: z.string(),
  name: z.string(),
  downloadable: z.boolean(),
  token: z.string(),
  createdAt: z.string(),
  expiresAt: z.string(),
}) satisfies z.ZodType<ShareResponse>;

const sharedTrackResponseSchema = z.object({
  id: z.string(),
  title: z.string(),
  artist: z.string(),
  album: z.string(),
  durationMs: z.number(),
  size: z.number(),
}) satisfies z.ZodType<SharedTrackResponse>;

export const sharedMusicResponseSchema = z.object({
  kind: shareKindSchema,
  name: z.string(),
  downloadable: z.boolean(),
  expiresAt: z.string(),
  tracks: z.array(sharedTrackResponseSchema),
}) satisfies z.ZodType<SharedMusicResponse>;

export const chapterVersionResponseSchema = z.object({
  // It becomes a part of the address of the next request.
  id: z.uuid(),
  version: z.string(),
  kid: z.string(),
}) satisfies z.ZodType<ChapterVersionResponse>;

export const chapterResponseSchema = chapterVersionResponseSchema.extend({
  sealed: z.string(),
}) satisfies z.ZodType<ChapterResponse>;

const selectionSchema = z.object({
  artists: z.array(z.string()),
  albums: z.array(z.string()),
  playlists: z.array(z.string()),
  tracks: z.array(z.string()),
}) satisfies z.ZodType<Selection>;

const downloadsSchema = z.discriminatedUnion("kind", [
  z.object({ kind: z.literal("everything") }),
  selectionSchema.extend({ kind: z.literal("selected") }),
  z.object({ kind: z.literal("nothing") }),
]) satisfies z.ZodType<Downloads>;

const syncResponseSchema = z.object({
  running: z.boolean(),
  wanted: count,
  ready: count,
  failed: count,
  problem: z.string().nullable(),
}) satisfies z.ZodType<SyncResponse>;

export const deviceResponseSchema = z.object({
  server: z.string().nullable(),
  online: z.boolean(),
  downloads: downloadsSchema,
  folder: z.string(),
  folderChangeable: z.boolean(),
  sync: syncResponseSchema,
}) satisfies z.ZodType<DeviceResponse>;

export const deviceKeyResponseSchema = z.object({
  key: z.string().nullable(),
}) satisfies z.ZodType<DeviceKeyResponse>;

export const savedFileResponseSchema = z.object({
  path: z.string(),
}) satisfies z.ZodType<SavedFileResponse>;
