// Plays a song in the app on a running emulator, from a small server on this machine, and checks
// that it goes on in the background, follows the media keys, plays without the server, and keeps a key.
//
//   node apps/apk/test/emulator.mjs <debug APK>

import { execFileSync } from "node:child_process";
import { setTimeout as sleep } from "node:timers/promises";
import { SERVER_PORT, serve, until } from "../../../packages/native/test/server.mjs";

const APP = "com.host39.homebeats";
const DEVTOOLS_PORT = 9222;

const adb = (...args) => execFileSync("adb", args, { encoding: "utf8" });
const shell = (command) => adb("shell", command);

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
