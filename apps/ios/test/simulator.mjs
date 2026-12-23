// Runs a debug build of the app in an iPhone simulator, and checks that it keeps songs from a small
// server on this machine, plays them without that server, and goes on in the background.
//
//   node apps/ios/test/simulator.mjs <Homebeats.app>

import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { setTimeout as sleep } from "node:timers/promises";
import { serve, until } from "../../../packages/native/test/server.mjs";

const APP = "com.host39.homebeats";
const REPORT_PORT = 3001;

const simctl = (...args) => execFileSync("xcrun", ["simctl", ...args], { encoding: "utf8" });

const script = readFileSync(new URL("page.js", import.meta.url), "utf8");
const start = () =>
  execFileSync("xcrun", ["simctl", "launch", "--terminate-running-process", phone, APP], {
    encoding: "utf8",
    env: { ...process.env, SIMCTL_CHILD_HOMEBEATS_TEST_SCRIPT: script },
  });

/** What the page said last, by event. */
const said = {};
const reports = createServer((request, response) => {
  let body = "";
  request.on("data", (part) => {
    body += part;
  });
  request.on("end", () => {
    const { event, value } = JSON.parse(body);
    said[event] = value;
    response.end();
  });
});
reports.listen(REPORT_PORT, "127.0.0.1");

const explain = () => JSON.stringify(said);
const playsOn = async (what) => {
  const before = said.position?.position ?? 0;
  await until(what, () => said.position?.position > before + 10, explain);
};

const { devices } = JSON.parse(simctl("list", "devices", "available", "-j"));
const phone = Object.values(devices)
  .flat()
  .find(({ name }) => name.startsWith("iPhone"))?.udid;
if (!phone) throw new Error("No iPhone simulator is installed.");

const server = await serve();
simctl("bootstatus", phone, "-b");
simctl("install", phone, process.argv[2]);
start();
try {
  await until("the songs are on the phone", () => said.synced === "Music", explain);

  server.closeAllConnections();
  await new Promise((resolve) => server.close(resolve));
  start();
  await until(
    "the app knows that the server is gone",
    () => said.position?.online === false,
    explain
  );
  await playsOn("it plays without the server");
  simctl("launch", phone, "com.apple.Preferences");
  await sleep(3000);
  await playsOn("it plays in the background");
  simctl("launch", phone, APP);
  await playsOn("it plays after it comes back");
} finally {
  simctl("io", phone, "screenshot", "ios-screen.png");
  simctl("shutdown", phone);
}
process.exit(0);
