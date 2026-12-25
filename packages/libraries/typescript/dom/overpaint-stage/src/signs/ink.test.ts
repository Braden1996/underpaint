import { describe, expect, test } from "bun:test";
import { page } from "./ink.ts";

function twoUprightStrokesAndDot(): { alpha: Uint8Array; width: number; height: number } {
  const [width, height] = [80, 40];
  const alpha = new Uint8Array(width * height);
  const box = (x0: number, x1: number, y0: number, y1: number): void => {
    for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) alpha[y * width + x] = 255;
  };
  box(10, 15, 8, 32);
  box(35, 40, 8, 32);
  box(60, 64, 28, 32);
  return { alpha, width, height };
}
const at = (p: ReturnType<typeof page>, x: number, y: number, channel: number): number =>
  p.data[(y * p.width + x) * 4 + channel] ?? -1;

describe("page", () => {
  const { alpha, width, height } = twoUprightStrokesAndDot();
  const made = page(alpha, width, height);
  test("writes from left to right", () => {
    expect(at(made, 12, 20, 0)).toBeLessThan(at(made, 37, 20, 0));
    expect(at(made, 37, 20, 0)).toBeLessThan(at(made, 62, 30, 0));
  });
  test("a stroke is drawn along its length", () => {
    expect(Math.abs(at(made, 12, 11, 0) - at(made, 12, 29, 0))).toBeGreaterThan(60);
    expect(Math.abs(at(made, 11, 20, 0) - at(made, 14, 20, 0))).toBeLessThan(25);
  });
  test("keeps the letters exactly as they were", () => {
    for (let p = 0; p < width * height; p++) expect(made.data[p * 4 + 1]).toBe(alpha[p] ?? 0);
  });
});
