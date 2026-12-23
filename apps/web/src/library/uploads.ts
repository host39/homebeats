// Uploads go on while the person looks at other screens.

import type { TrackResponse } from "@homebeats/contracts";
import { describe } from "@web/api/client";
import { uploadTrack } from "@web/api/library";
import { useSyncExternalStore } from "react";

export type Upload = {
  id: number;
  name: string;
  /** `known` means that the library already had the file. */
  status: "waiting" | "running" | "added" | "known" | "failed";
  problem?: string;
  /** How much of it is sent, from 0 to 1. */
  sent: number;
  /** What the file became. */
  track?: TrackResponse;
};

/** The server takes a few at once from everyone together. */
const AT_ONCE = 3;

const listeners = new Set<() => void>();
const files = new Map<number, File>();
let uploads: Upload[] = [];
let count = 0;
let running = 0;

function set(next: Upload[]): void {
  uploads = next;
  for (const listener of listeners) listener();
}

function change(id: number, changes: Partial<Upload>): void {
  set(uploads.map((upload) => (upload.id === id ? { ...upload, ...changes } : upload)));
}

async function work(added: () => void): Promise<void> {
  const next = uploads.find((upload) => upload.status === "waiting");
  const file = next && files.get(next.id);
  if (!next || !file || running >= AT_ONCE) return;
  running += 1;
  change(next.id, { status: "running" });
  try {
    const { created, track } = await uploadTrack(file, (sent) => change(next.id, { sent }));
    change(next.id, { status: created ? "added" : "known", track });
    added();
  } catch (error) {
    change(next.id, { status: "failed", problem: describe(error) });
  }
  files.delete(next.id);
  running -= 1;
  await work(added);
}

/** Sends files to the library. `added` runs after each new track. */
export function upload(chosen: File[], added: () => void): void {
  const queued = chosen.map((file): Upload => {
    count += 1;
    files.set(count, file);
    return { id: count, name: file.name, status: "waiting", sent: 0 };
  });
  set([...uploads, ...queued]);
  for (let worker = 0; worker < AT_ONCE; worker++) void work(added);
}

export function clearUploads(): void {
  set(uploads.filter((entry) => entry.status === "waiting" || entry.status === "running"));
}

export function useUploads(): Upload[] {
  return useSyncExternalStore(
    (listener) => {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    () => uploads
  );
}
