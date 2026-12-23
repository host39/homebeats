// What the native apps add: the server's address, and music kept on this device.

import {
  type Downloads,
  detailsResponseSchema,
  deviceKeyResponseSchema,
  deviceResponseSchema,
  listResponseSchema,
  savedFileResponseSchema,
} from "@homebeats/contracts";
import { apiFetch, type RequestOptions, send, withQuery } from "@web/api/client";
import { z } from "zod";

const device = detailsResponseSchema(deviceResponseSchema);
const deviceKey = detailsResponseSchema(deviceKeyResponseSchema);
const saved = detailsResponseSchema(savedFileResponseSchema);

async function call(path: string, options?: RequestOptions) {
  return (await apiFetch(path, device, options)).data;
}

export const fetchDevice = () => call("/device");

export const chooseServer = (address: string) =>
  call("/device/server", { method: "PUT", json: { address } });

/** Also forgets who is signed in. */
export const forgetServer = () => call("/device/server", { method: "DELETE" });

export const chooseDownloads = (downloads: Downloads) =>
  call("/device/downloads", { method: "PUT", json: downloads });

/** Asks for a folder with the system's own dialog. */
export const chooseFolder = () => call("/device/folder", { method: "POST" });

/** The ids of all tracks that are on this device. */
export async function fetchKeptTracks() {
  return (await apiFetch("/device/tracks", listResponseSchema(z.string()))).items;
}

export const syncNow = () => call("/device/sync", { method: "POST" });

/** The secret store of the system. It forgets the key when the person signs out. */
export const deviceKeys = {
  read: async () => (await apiFetch("/device/key", deviceKey)).data.key,
  write: (key: string) => send("/device/key", { method: "PUT", json: { key } }),
  remove: () => send("/device/key", { method: "DELETE" }),
};

/** Saves a file for other programs and answers where it is. */
export async function saveOnDevice(name: string, body: Blob) {
  const path = withQuery("/device/files", { name });
  return (await apiFetch(path, saved, { method: "POST", body })).data.path;
}

export async function saveTrackOnDevice(id: string) {
  return (await apiFetch(`/device/tracks/${id}/file`, saved, { method: "POST" })).data.path;
}
