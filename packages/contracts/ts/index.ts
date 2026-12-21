// Zod schemas for the API contracts. The Rust structs in `packages/contracts/src/` are the source
// of truth: `make contracts` regenerates the types in `ts/generated/`, and each schema below must
// satisfy its generated type, so drift fails `pnpm type-check`.

import type { AlbumResponse } from "@contracts/generated/AlbumResponse";
import type { ArtistResponse } from "@contracts/generated/ArtistResponse";
import type { ErrorResponse } from "@contracts/generated/ErrorResponse";
import type { FolderResponse } from "@contracts/generated/FolderResponse";
import type { GenreResponse } from "@contracts/generated/GenreResponse";
import type { HealthResponse } from "@contracts/generated/HealthResponse";
import type { LibraryResponse } from "@contracts/generated/LibraryResponse";
import type { MediaTicketResponse } from "@contracts/generated/MediaTicketResponse";
import type { ReadyResponse } from "@contracts/generated/ReadyResponse";
import type { RootResponse } from "@contracts/generated/RootResponse";
import type { ScanResponse } from "@contracts/generated/ScanResponse";
import type { SearchResponse } from "@contracts/generated/SearchResponse";
import type { TrackResponse } from "@contracts/generated/TrackResponse";
import { z } from "zod";

export type { AlbumOrder } from "@contracts/generated/AlbumOrder";
export type { AlbumResponse } from "@contracts/generated/AlbumResponse";
export type { ArtistResponse } from "@contracts/generated/ArtistResponse";
export type { DetailsResponse } from "@contracts/generated/DetailsResponse";
export type { ErrorResponse } from "@contracts/generated/ErrorResponse";
export type { FolderResponse } from "@contracts/generated/FolderResponse";
export type { GenreResponse } from "@contracts/generated/GenreResponse";
export type { HealthResponse } from "@contracts/generated/HealthResponse";
export type { LibraryResponse } from "@contracts/generated/LibraryResponse";
export type { ListResponse } from "@contracts/generated/ListResponse";
export type { MediaTicketResponse } from "@contracts/generated/MediaTicketResponse";
export type { ReadyResponse } from "@contracts/generated/ReadyResponse";
export type { RootResponse } from "@contracts/generated/RootResponse";
export type { ScanResponse } from "@contracts/generated/ScanResponse";
export type { SearchResponse } from "@contracts/generated/SearchResponse";
export type { TrackOrder } from "@contracts/generated/TrackOrder";
export type { TrackResponse } from "@contracts/generated/TrackResponse";

export const REQUEST_ID_HEADER = "X-Request-Id";

export const rootResponseSchema = z.object({
  status: z.string(),
}) satisfies z.ZodType<RootResponse>;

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
  scan: scanResponseSchema,
}) satisfies z.ZodType<LibraryResponse>;

export const artistResponseSchema = z.object({
  id: z.string(),
  name: z.string(),
  albumCount: count,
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
  size: count,
  path: z.string(),
  addedAt: z.string(),
  changeable: z.boolean(),
}) satisfies z.ZodType<TrackResponse>;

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

export const searchResponseSchema = z.object({
  artists: z.array(artistResponseSchema),
  albums: z.array(albumResponseSchema),
  tracks: z.array(trackResponseSchema),
}) satisfies z.ZodType<SearchResponse>;

export const mediaTicketResponseSchema = z.object({
  ticket: z.string(),
  expiresAt: z.string(),
}) satisfies z.ZodType<MediaTicketResponse>;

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
