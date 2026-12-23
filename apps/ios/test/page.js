// Runs in the app's page at each load, in a debug build that `simulator.mjs` started. It chooses
// the server, waits for the songs, and after the next start plays them without the server.

(() => {
  const DEVICE = window.homebeatsDevice;
  const STEP = "homebeats.test";
  const json = { "content-type": "application/json" };
  const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
  const report = (event, value) =>
    fetch("http://127.0.0.1:3001", {
      method: "POST",
      mode: "no-cors",
      body: JSON.stringify({ event, value }),
    });
  const device = async (path, options) => (await fetch(DEVICE + path, options)).json();

  async function choose() {
    const body = JSON.stringify({ address: "http://127.0.0.1:3000" });
    await device("/device/server", { method: "PUT", headers: json, body });
    localStorage.setItem("homebeats.username", "sam");
    localStorage.setItem("homebeats.token", "test");
    localStorage.setItem(STEP, "sync");
    location.href = "/songs";
  }

  async function sync() {
    for (;;) {
      const { sync, folder } = (await device("/device")).data;
      if (sync.ready === 2 && !sync.running) {
        localStorage.setItem(STEP, "play");
        await report("synced", folder);
        return;
      }
      await sleep(500);
    }
  }

  async function play() {
    if (location.pathname !== "/songs") {
      location.href = "/songs";
      return;
    }
    const name = (button) => button.getAttribute("aria-label") ?? button.textContent.trim();
    const find = () =>
      [...document.querySelectorAll("button")].find((one) => name(one) === "Shuffle All");
    while (!find()) await sleep(500);
    find().click();
    for (;;) {
      await sleep(1000);
      const { online } = (await device("/device")).data;
      const { position } = JSON.parse(localStorage.getItem("homebeats.player") ?? "{}");
      await report("position", { position, online });
    }
  }

  addEventListener("load", () => {
    const steps = { sync, play };
    const step = steps[localStorage.getItem(STEP)] ?? choose;
    step().catch((error) => report("failed", String(error)));
  });
})();
