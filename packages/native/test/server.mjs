// A small Homebeats server with two songs, for the tests of the apps on a phone.

import { createServer } from "node:http";
import { setTimeout as sleep } from "node:timers/promises";

export const SERVER_PORT = 3000;
const SECONDS = 120;
const WAIT_SECONDS = 60;
const CREATED = "2026-01-01T00:00:00Z";

export async function until(what, check, explain = () => "") {
  for (let second = 0; second < WAIT_SECONDS; second++) {
    // The page or the app may not be there yet.
    const result = await Promise.resolve()
      .then(check)
      .catch(() => undefined);
    if (result) {
      console.log(`ok: ${what}`);
      return result;
    }
    await sleep(1000);
  }
  throw new Error(`Timed out: ${what}. ${await explain()}`);
}

/** A quiet tone, so that the player has something to play. */
function tone() {
  const rate = 8000;
  const samples = rate * SECONDS;
  const file = Buffer.alloc(44 + samples * 2);
  file.write("RIFF", 0);
  file.writeUInt32LE(36 + samples * 2, 4);
  file.write("WAVEfmt ", 8);
  file.writeUInt32LE(16, 16);
  file.writeUInt16LE(1, 20);
  file.writeUInt16LE(1, 22);
  file.writeUInt32LE(rate, 24);
  file.writeUInt32LE(rate * 2, 28);
  file.writeUInt16LE(2, 32);
  file.writeUInt16LE(16, 34);
  file.write("data", 36);
  file.writeUInt32LE(samples * 2, 40);
  for (let i = 0; i < samples; i++) {
    file.writeInt16LE(Math.round(2000 * Math.sin((2 * Math.PI * 440 * i) / rate)), 44 + i * 2);
  }
  return file;
}

function track(id, size) {
  return {
    id,
    albumId: "album",
    artistId: "artist",
    title: `Song ${id}`,
    artist: "Band",
    album: "First",
    albumArtist: "Band",
    genre: null,
    year: null,
    trackNumber: Number(id),
    discNumber: null,
    durationMs: SECONDS * 1000,
    contentType: "audio/wav",
    bitrateKbps: null,
    sampleRate: null,
    channels: null,
    bitDepth: null,
    size,
    path: `First/Song ${id}.wav`,
    addedAt: CREATED,
    modifiedAt: CREATED,
    changeable: true,
  };
}

export function serve() {
  const file = tone();
  const tracks = [track("1", file.length), track("2", file.length)];
  const changes = { tracks, removed: [], cursor: "1", more: false, fromStart: false };
  const user = {
    id: "00000000-0000-4000-8000-000000000001",
    username: "sam",
    displayName: "Sam",
    role: "administrator",
    disabled: false,
    pending: false,
    createdAt: CREATED,
    updatedAt: CREATED,
  };
  const answers = {
    "/health": { status: "healthy" },
    "/api/auth/me": { data: user },
    "/api/v1/changes": { data: changes },
    "/api/v1/tracks": { items: tracks, total: tracks.length },
  };
  const server = createServer((request, response) => {
    const { pathname } = new URL(request.url, "http://localhost");
    if (/^\/api\/v1\/tracks\/\d\/download$/.test(pathname)) {
      response.setHeader("content-type", "audio/wav");
      response.end(file);
      return;
    }
    const answer = answers[pathname] ?? { items: [], total: 0 };
    response.setHeader("content-type", "application/json");
    response.end(JSON.stringify(answer));
  });
  return new Promise((resolve) => server.listen(SERVER_PORT, () => resolve(server)));
}
