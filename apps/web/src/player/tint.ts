// The flat colour behind the player, taken from the cover.

import { withQuery } from "@web/api/client";
import { API_URL } from "@web/config";
import { useTicket } from "@web/player/useTicket";
import { usePreferences } from "@web/preferences";
import { useEffect } from "react";

const SIDE = 16;
/** Pale and dark enough that text keeps its contrast on any cover. */
const LIGHT = { most: 32, lightness: 89 };
const DARK = { most: 18, lightness: 15 };

/** Hue in degrees and saturation in percent of the average colour. Vivid pixels count more. */
export function average(pixels: Uint8ClampedArray): { hue: number; saturation: number } {
  let [red, green, blue, total] = [0, 0, 0, 0];
  for (let at = 0; at < pixels.length; at += 4) {
    const [r = 0, g = 0, b = 0] = pixels.subarray(at, at + 3);
    const weight = 1 + Math.max(r, g, b) - Math.min(r, g, b);
    red += r * weight;
    green += g * weight;
    blue += b * weight;
    total += weight;
  }
  [red, green, blue] = [red / total / 255, green / total / 255, blue / total / 255];
  const high = Math.max(red, green, blue);
  const low = Math.min(red, green, blue);
  const range = high - low;
  if (range === 0) return { hue: 0, saturation: 0 };
  let hue = 4 + (red - green) / range;
  if (high === red) hue = ((green - blue) / range + 6) % 6;
  else if (high === green) hue = 2 + (blue - red) / range;
  const saturation = range / (1 - Math.abs(high + low - 1));
  return { hue: Math.round(hue * 60), saturation: Math.round(saturation * 100) };
}

async function colours(address: string): Promise<[string, string]> {
  const image = new Image();
  image.crossOrigin = "anonymous";
  image.src = address;
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = SIDE;
  canvas.height = SIDE;
  const context = canvas.getContext("2d");
  if (!context) throw new Error("There is no canvas.");
  context.drawImage(image, 0, 0, SIDE, SIDE);
  const { hue, saturation } = average(context.getImageData(0, 0, SIDE, SIDE).data);
  const css = ({ most, lightness }: typeof LIGHT) =>
    `hsl(${hue} ${Math.min(saturation, most)}% ${lightness}%)`;
  return [css(LIGHT), css(DARK)];
}

export function useTint(trackId: string | undefined): void {
  const ticket = useTicket();
  const { tint } = usePreferences();
  useEffect(() => {
    const { style } = document.documentElement;
    const set = (light: string | null, dark: string | null) => {
      style.setProperty("--tint-light", light);
      style.setProperty("--tint-dark", dark);
    };
    if (!tint || !trackId) {
      set("var(--color-canvas)", "var(--color-canvas)");
      return;
    }
    if (!ticket) return;
    let current = true;
    const address = withQuery(`/api/v1/tracks/${trackId}/artwork`, { size: 64, ticket });
    colours(`${API_URL}${address}`).then(
      ([light, dark]) => current && set(light, dark),
      // There is no cover: the colour of the style sheet.
      () => current && set(null, null)
    );
    return () => {
      current = false;
    };
  }, [trackId, ticket, tint]);
}
