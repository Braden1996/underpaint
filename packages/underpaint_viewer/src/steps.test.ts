import { describe, expect, test } from "bun:test";

import type { Movie } from "./movie.ts";
import { stepKey, stepShot } from "./steps.ts";

const movie = {
  scenes: [{ shots: [{ start: 0 }, { start: 2 }] }, { shots: [{ start: 5 }] }],
  frames: [{ key: { film: 0.5 } }, { key: { film: 3 } }, { key: { film: 5 } }],
} as unknown as Movie;

const steppedShot = (time: number, way: 1 | -1): number | undefined => {
  let target: number | undefined;
  stepShot(
    {
      movie,
      windows: [],
      scope: "movie",
      player: {
        time,
        seek: (second) => {
          target = second;
        },
      },
      send: () => undefined,
    },
    way,
  );
  return target;
};

const steppedKey = (time: number, way: 1 | -1): number | undefined => {
  let target: number | undefined;
  stepKey(
    {
      movie,
      windows: [],
      scope: "movie",
      player: { time, seek: () => undefined },
      seek: (second) => {
        target = second;
      },
    },
    way,
  );
  return target;
};

describe("the buttons beside play", () => {
  test("go to the next shot, over the end of a scene too", () => {
    expect(steppedShot(0, 1)).toBe(2);
    expect(steppedShot(2, 1)).toBe(5);
    expect(steppedShot(6, 1)).toBeUndefined();
  });

  test("go back to the beginning of a shot first, and then to the one before", () => {
    expect(steppedShot(4, -1)).toBe(2);
    expect(steppedShot(2.1, -1)).toBe(0);
    expect(steppedShot(0, -1)).toBe(0);
  });
});

test("the arrows go by key frame", () => {
  expect(steppedKey(0.5, 1)).toBe(3);
  expect(steppedKey(3, -1)).toBe(0.5);
  expect(steppedKey(5, 1)).toBeUndefined();
});
