import { expect, test } from "@rstest/core";
import { average } from "@web/player/tint";

test("the average colour of a cover", () => {
  expect(average(new Uint8ClampedArray([255, 0, 0, 255]))).toEqual({ hue: 0, saturation: 100 });
  expect(average(new Uint8ClampedArray([0, 0, 255, 255]))).toEqual({ hue: 240, saturation: 100 });
  expect(average(new Uint8ClampedArray([90, 90, 90, 255])).saturation).toBe(0);
});

test("a grey border does not hide the vivid part", () => {
  const { hue, saturation } = average(new Uint8ClampedArray([0, 200, 0, 255, 128, 128, 128, 255]));
  expect(hue).toBe(120);
  expect(saturation).toBeGreaterThan(50);
});
