// Media keys, headsets, and the lock screen. Browsers have the Media Session API for them. The
// Android app's web view does not, so the app shows the controls itself (`PlaybackService.kt`).

import type { PlayerTrack } from "@web/player/queue";

export type Controls = {
  play: () => unknown;
  pause: () => unknown;
  next: () => void;
  previous: () => void;
  /** To this second. */
  seek: (seconds: number) => void;
};

export type Playback = {
  track: PlayerTrack;
  /** The address of the cover. */
  artwork: string;
  playing: boolean;
  /** Seconds. */
  position: number;
  duration: number;
};

type AndroidCommand = CustomEvent<{ command: keyof Controls; position: number }>;

const ANDROID_EVENT = "homebeats:playback";

export function listenToControls(controls: Controls): void {
  if (window.homebeatsPlayback) {
    window.addEventListener(ANDROID_EVENT, (event) => {
      const { command, position } = (event as AndroidCommand).detail;
      controls[command](position / 1000);
    });
    return;
  }
  if (!("mediaSession" in navigator)) return;
  const session = navigator.mediaSession;
  session.setActionHandler("play", controls.play);
  session.setActionHandler("pause", controls.pause);
  session.setActionHandler("nexttrack", controls.next);
  session.setActionHandler("previoustrack", controls.previous);
  session.setActionHandler("seekto", (details) => controls.seek(details.seekTime ?? 0));
}

export function showPlayback({ track, artwork, playing, position, duration }: Playback): void {
  const { title, artist, album } = track;
  const src = new URL(artwork, window.location.href).href;
  if (window.homebeatsPlayback) {
    const ms = (seconds: number) => Math.round(seconds * 1000);
    const times = { position: ms(position), duration: ms(duration) };
    const shown = { title, artist, album, artwork: src, playing, ...times };
    window.homebeatsPlayback.show(JSON.stringify(shown));
    return;
  }
  if (!("mediaSession" in navigator)) return;
  const session = navigator.mediaSession;
  session.metadata = new MediaMetadata({ title, artist, album, artwork: [{ src }] });
  session.playbackState = playing ? "playing" : "paused";
}
