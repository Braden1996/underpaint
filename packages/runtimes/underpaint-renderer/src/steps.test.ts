import { describe, expect, test } from "bun:test";

import type { Desk } from "./desk.ts";
import { movieOf } from "./movie.ts";
import { stepKey, stepShot } from "./steps.ts";

const desk = (script: string, cuts: [id: string, start: number, end: number, key: number][]): Desk => ({
  script,
  scene: { id: script, picture: [16, 9], cast: [], props: [], shots: [] },
  shots: cuts.map(([id, start, end]) => ({ id, start, end, deeds: [], sights: [] })),
  keys: cuts.map(([shot, , , film]) => ({
    shot,
    film,
    kind: "opening",
    why: "Opens",
    fixes: "The room",
    worth: 1,
    paint: true,
    people: [],
  })),
  sounds: [],
  people: [],
  handled: [],
  air: {
    above: [0, 0, 0],
    below: [0, 0, 0],
    beam: [0, 0, 0],
    sun: [0, 0, 1],
    top: [0, 0, 0],
    low: [0, 0, 0],
    haze: 0,
    exposure: 1,
  },
  findings: [],
  shown: [],
  look: { score: 100, shots: [], gaps: [] },
  prompt: "",
  stills: [],
  thumbs: [],
  takes: [],
  pictures: [],
  portraits: [],
});

const movie = movieOf("Two rooms", [
  desk("hall", [
    ["wide", 0, 2, 0.5],
    ["close", 2, 5, 3],
  ]),
  desk("cellar", [["stairs", 0, 2, 0]]),
]);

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
