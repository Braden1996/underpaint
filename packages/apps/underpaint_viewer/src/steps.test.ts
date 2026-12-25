import { describe, expect, test } from "bun:test";

import type { Movie } from "./movie.ts";
import { keyFrom, shotFrom } from "./steps.ts";

const movie = {
  scenes: [{ shots: [{ start: 0 }, { start: 2 }] }, { shots: [{ start: 5 }] }],
  frames: [{ key: { film: 0.5 } }, { key: { film: 3 } }, { key: { film: 5 } }],
} as unknown as Movie;

describe("the buttons beside play", () => {
  test("go to the next shot, over the end of a scene too", () => {
    expect(shotFrom(movie, 0, 1)).toBe(2);
    expect(shotFrom(movie, 2, 1)).toBe(5);
    expect(shotFrom(movie, 6, 1)).toBeUndefined();
  });

  test("go back to the beginning of a shot first, and then to the one before", () => {
    expect(shotFrom(movie, 4, -1)).toBe(2);
    expect(shotFrom(movie, 2.1, -1)).toBe(0);
    expect(shotFrom(movie, 0, -1)).toBe(0);
  });
});

test("the arrows go by key frame", () => {
  expect(keyFrom(movie, 0.5, 1)).toBe(3);
  expect(keyFrom(movie, 3, -1)).toBe(0.5);
  expect(keyFrom(movie, 5, 1)).toBeUndefined();
});
