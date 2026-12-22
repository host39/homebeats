import { log } from "@web/logging";
import { useEffect } from "react";

/** Keeps the screen on while `wanted`, in browsers that can. */
export function useWakeLock(wanted: boolean): void {
  useEffect(() => {
    if (!wanted || !("wakeLock" in navigator)) return;
    let ended = false;
    let lock: WakeLockSentinel | undefined;
    const request = async () => {
      if (document.visibilityState !== "visible") return;
      try {
        const got = await navigator.wakeLock.request("screen");
        if (ended) await got.release();
        else lock = got;
      } catch {
        // For example with a low battery.
        log("info", "web.wake-lock.refused");
      }
    };
    void request();
    // Browsers take the lock back when the page is hidden.
    document.addEventListener("visibilitychange", request);
    return () => {
      ended = true;
      document.removeEventListener("visibilitychange", request);
      void lock?.release();
    };
  }, [wanted]);
}
