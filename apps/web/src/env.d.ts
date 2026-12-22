/// <reference types="@rsbuild/core/types" />

declare module "*.svg" {
  const src: string;
  export default src;
}

interface Window {
  homebeatsDevice?: string;
  /** Set by the Android app (`MainActivity.kt`). */
  homebeatsPlayback?: { show: (playback: string) => void };
}
