import { expect, test } from "bun:test";

import { layOut } from "./frame.ts";

test("a wide screen shows the whole picture at its foot", () => {
  const { frame } = layOut(1920, 1080, 330);
  expect(frame[0]).toBeCloseTo(0);
  expect(frame[2]).toBe(1920);
  expect(frame[1] + frame[3]).toBeCloseTo(1080);
});

test("on a low screen the picture goes down, so that no head stands in the words", () => {
  const { frame } = layOut(1280, 620, 330);
  expect(frame[1] + frame[3] * 0.17).toBeGreaterThanOrEqual(330);
});

test("on a low screen the largest piece of glass fits under the words", () => {
  const { glass, room } = layOut(1280, 620, 330);
  expect(room[1]).toBeGreaterThan(330);
  expect(room[1] + glass * 2).toBeLessThan(room[3]);
});

test("a phone shows the part of the film where most happens", () => {
  const { frame } = layOut(390, 844, 360);
  for (const across of [0.4, 0.56]) {
    const place = frame[0] + frame[2] * across;
    expect(place).toBeGreaterThan(0);
    expect(place).toBeLessThan(390);
  }
});

test("from inside the glass the film fills every screen", () => {
  for (const [width, height] of [
    [390, 844],
    [1440, 900],
    [2560, 900],
  ] as const) {
    const [left, top, wide, high] = layOut(width, height, 330).inside;
    expect(Math.max(left, top)).toBeLessThanOrEqual(0);
    expect(left + wide).toBeGreaterThanOrEqual(width);
    expect(top + high).toBeGreaterThanOrEqual(height);
  }
});
