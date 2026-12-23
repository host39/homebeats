// Plays a song in the app on a running emulator, from a small server on this machine, and checks
// that it goes on in the background, follows the media keys, plays without the server, and keeps a key.
//
//   node apps/apk/test/emulator.mjs <debug APK>

import { execFileSync } from "node:child_process";
import { createServer } from "node:http";
import { setTimeout as sleep } from "node:timers/promises";

const APP = "com.host39.homebeats";
const SERVER_PORT = 3000;
const DEVTOOLS_PORT = 9222;
const SECONDS = 120;
const WAIT_SECONDS = 60;
const CREATED = "2026-01-01T00:00:00Z";

const adb = (...args) => execFileSync("adb", args, { encoding: "utf8" });
const shell = (command) => adb("shell", command);

async function until(what, check, explain = () => "") {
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

function serve() {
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

/** Runs scripts in the app's page. */
async function openPage() {
  const pid = await until("the app runs", () => shell(`pidof ${APP}`).trim());
  adb("forward", `tcp:${DEVTOOLS_PORT}`, `localabstract:webview_devtools_remote_${pid}`);
  const target = await until("the page opens", async () => {
    const list = await fetch(`http://localhost:${DEVTOOLS_PORT}/json`);
    return (await list.json()).find((page) => page.url.startsWith("http://tauri.localhost"));
  });
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((resolve) => socket.addEventListener("open", resolve, { once: true }));
  let calls = 0;
  const waiting = new Map();
  socket.addEventListener("message", ({ data }) => {
    const { id, result, error } = JSON.parse(data);
    waiting.get(id)?.({ exceptionDetails: error, ...result });
    waiting.delete(id);
  });
  const run = (expression) => {
    calls += 1;
    const id = calls;
    const params = { expression, awaitPromise: true, returnByValue: true, userGesture: true };
    socket.send(JSON.stringify({ id, method: "Runtime.evaluate", params }));
    return new Promise((resolve, reject) => {
      waiting.set(id, ({ result, exceptionDetails }) => {
        if (exceptionDetails) reject(new Error(JSON.stringify(exceptionDetails)));
        else resolve(result.value);
      });
    });
  };
  await until("the page has loaded", () =>
    run(`document.readyState === "complete" && document.querySelector("button") !== null`)
  );
  return run;
}

const press = (label) =>
  `(() => {
    const name = (button) => button.getAttribute("aria-label") ?? button.innerText.trim();
    const button = [...document.querySelectorAll("button")].find((one) => name(one) === "${label}");
    button?.click();
    return button !== undefined;
  })()`;

/** What Android shows on the lock screen. */
function session() {
  const dump = shell("dumpsys media_session");
  const start = dump.indexOf(`package=${APP}`);
  const own = start < 0 ? "" : dump.slice(start);
  return {
    playing: own.match(/\{state=(\w+)/)?.[1] === "PLAYING",
    title: own.match(/description=([^,]*)/)?.[1],
  };
}

/** As from a headset. */
const mediaKey = (key) => shell(`cmd media_session dispatch ${key}`);

/** The player's own clock, which only moves while music plays. */
const position = (run) =>
  run(`JSON.parse(localStorage.getItem("homebeats.player") ?? "{}").position ?? 0`);

async function playsOn(run, what) {
  const before = await position(run);
  await until(what, async () => (await position(run)) > before + 4);
}

const server = await serve();
adb("install", "-r", process.argv[2]);
adb("reverse", `tcp:${SERVER_PORT}`, `tcp:${SERVER_PORT}`);
shell(`am start -W -n ${APP}/.MainActivity`);
let run = await openPage();

const device = (path, options = {}) =>
  run(`fetch(window.homebeatsDevice + "${path}", ${JSON.stringify(options)})
    .then((answer) => answer.json())`);
await until("it finds the server", async () => {
  const body = JSON.stringify({ address: `http://localhost:${SERVER_PORT}` });
  const headers = { "content-type": "application/json" };
  return (await device("/device/server", { method: "PUT", headers, body })).data.server;
});
await run(`localStorage.setItem("homebeats.username", "sam");
  localStorage.setItem("homebeats.token", "test"); location.href = "/songs"; true`);
await until(
  "the songs are on the phone",
  async () => {
    const { sync } = (await device("/device")).data;
    return sync.ready === 2 && !sync.running;
  },
  async () => JSON.stringify([await device("/device"), await run("document.body.innerText")])
);
await run(`fetch(window.homebeatsDevice + "/device/key", {
    method: "PUT",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ key: "a key" }),
  }).then((answer) => answer.status)`);
console.log(shell(`ls -R /storage/emulated/0/Android/media/${APP}`));

await until("a song starts", () => run(press("Shuffle All")));
await until("Android shows it", () => session().playing);
await playsOn(run, "it plays");
shell("input keyevent KEYCODE_HOME");
await sleep(3000);
await playsOn(run, "it plays in the background");
shell("input keyevent KEYCODE_SLEEP");
await sleep(3000);
await playsOn(run, "it plays with the screen off");

await run(`window.commands = [];
  addEventListener("homebeats:playback", (event) => window.commands.push(event.detail)); true`);
const explainKey = async () =>
  JSON.stringify([
    await run("window.commands"),
    session(),
    shell("logcat -d -s MediaSessionService"),
  ]);
mediaKey("pause");
await until("the media key pauses it", () => !session().playing, explainKey);
mediaKey("play");
await until("the media key plays it", () => session().playing, explainKey);
const { title } = session();
mediaKey("next");
await until("the media key skips it", () => session().title !== title, explainKey);
await playsOn(run, "the next song plays");

server.closeAllConnections();
await new Promise((resolve) => server.close(resolve));
shell("input keyevent KEYCODE_WAKEUP");
shell(`am force-stop ${APP}`);
shell(`am start -W -n ${APP}/.MainActivity`);
run = await openPage();
await until(
  "the key is still there",
  async () => (await device("/device/key")).data.key === "a key"
);
await until("the song is still there without the server", () => run(press("Play")));
await playsOn(run, "it plays without the server");
process.exit(0);
