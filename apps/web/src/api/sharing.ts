import {
  type CreateShareRequest,
  detailsResponseSchema,
  importResponseSchema,
  listResponseSchema,
  newPlayerPasswordResponseSchema,
  playerPasswordResponseSchema,
  sharedMusicResponseSchema,
  shareResponseSchema,
} from "@homebeats/contracts";
import { apiFetch, send, withQuery } from "@web/api/client";
import { API_URL } from "@web/config";

const V1 = "/api/v1";

export async function fetchShares() {
  return (await apiFetch(`${V1}/shares`, listResponseSchema(shareResponseSchema))).items;
}

export async function createShare(json: CreateShareRequest) {
  const schema = detailsResponseSchema(shareResponseSchema);
  return (await apiFetch(`${V1}/shares`, schema, { method: "POST", json })).data;
}

export async function deleteShare(id: string) {
  await send(`${V1}/shares/${id}`, { method: "DELETE" });
}

/** What a link opens. Works without an account. */
export async function openShare(link: string) {
  const path = withQuery(`${V1}/shared`, { link });
  return (await apiFetch(path, detailsResponseSchema(sharedMusicResponseSchema))).data;
}

export function sharedFile(kind: "stream" | "download" | "artwork", id: string, link: string) {
  return `${API_URL}${withQuery(`${V1}/shared/tracks/${id}/${kind}`, { link })}`;
}

export async function fetchImports() {
  return (await apiFetch(`${V1}/imports`, listResponseSchema(importResponseSchema))).items;
}

export async function startImport(address: string, wholeList: boolean) {
  await send(`${V1}/imports`, { method: "POST", json: { address, wholeList } });
}

export async function cancelImport(id: string) {
  await send(`${V1}/imports/${id}`, { method: "DELETE" });
}

export async function fetchPlayerPassword() {
  const schema = detailsResponseSchema(playerPasswordResponseSchema.nullable());
  return (await apiFetch(`${V1}/player-password`, schema)).data;
}

export async function createPlayerPassword() {
  const schema = detailsResponseSchema(newPlayerPasswordResponseSchema);
  return (await apiFetch(`${V1}/player-password`, schema, { method: "POST" })).data;
}

export async function deletePlayerPassword() {
  await send(`${V1}/player-password`, { method: "DELETE" });
}
