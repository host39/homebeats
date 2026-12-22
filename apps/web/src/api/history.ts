import {
  chapterResponseSchema,
  chapterVersionResponseSchema,
  detailsResponseSchema,
  listResponseSchema,
  type SaveChapterRequest,
} from "@homebeats/contracts";
import { ApiError, apiFetch, send, withQuery } from "@web/api/client";

const HISTORY = "/api/v1/history";

export async function fetchChapters() {
  return (await apiFetch(HISTORY, listResponseSchema(chapterVersionResponseSchema))).items;
}

/** `null` when another device deleted it. */
export async function fetchChapter(id: string) {
  try {
    const body = await apiFetch(`${HISTORY}/${id}`, detailsResponseSchema(chapterResponseSchema));
    return body.data;
  } catch (error) {
    if (error instanceof ApiError && error.status === 404) return null;
    throw error;
  }
}

/** Answers the new version. */
export async function saveChapter(id: string, json: SaveChapterRequest): Promise<string> {
  const schema = detailsResponseSchema(chapterVersionResponseSchema);
  return (await apiFetch(`${HISTORY}/${id}`, schema, { method: "PUT", json })).data.version;
}

export async function deleteChapter(id: string, version: string): Promise<void> {
  await send(withQuery(`${HISTORY}/${id}`, { version }), { method: "DELETE" });
}
