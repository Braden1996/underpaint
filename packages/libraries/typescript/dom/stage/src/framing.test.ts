import { describe, expect, test } from "bun:test";

import type { Triple } from "./scene.ts";
import { type Free, frame, type Lens, type Subject, worth } from "./framing.ts";

const lens: Lens = { across: 0.62, up: 0.36, free: [-1, 1, -1, 1] };
const person = (x: number, y: number, weight = 1): Subject["points"][number] => ({
  at: [x, y, 0.85],
  tall: 1.7,
  weight,
});
/** Two people who face each other, and a camera south of them. */
const talk: Subject = {
  camera: [0, -4, 1.6],
  ahead: [0, 1, 0],
  points: [person(-0.7, 0), person(0.7, 0)],
  isBlocked: () => false,
};

/** Where a place is in the picture, from -1 to 1. */
const seen = ({ eye, target }: ReturnType<typeof frame>, place: Triple): [number, number] => {
  const way = target.map((one, axis) => one - (eye.at(axis) ?? 0));
  const long = Math.hypot(...way);
  const [x = 0, y = 0, z = 0] = way.map((one) => one / long);
  const flat = Math.hypot(x, y);
  const [a, b, c] = [place[0] - eye[0], place[1] - eye[1], place[2] - eye[2]];
  const depth = a * x + b * y + c * z;
  const right = (a * y - b * x) / flat;
  const up = (-a * x * z - b * y * z) / flat + c * flat;
  return [right / depth / lens.across, up / depth / lens.up];
};

const isIn = ([x, y]: [number, number], [left, right, low, high]: Free): boolean =>
  x > left && x < right && y > low && y < high;

describe("the view of the stage", () => {
  test("shows everybody and the film camera, from behind the camera", () => {
    const view = frame(talk, lens);
    for (const { at } of talk.points) expect(isIn(seen(view, at), lens.free)).toBe(true);
    expect(isIn(seen(view, talk.camera), lens.free)).toBe(true);
    expect(view.eye[1]).toBeLessThan(0);
    expect(view.eye[2]).toBeGreaterThan(1);
    // Left stays left, as in the film.
    expect(seen(view, [-0.7, 0, 0.85])[0]).toBeLessThan(seen(view, [0.7, 0, 0.85])[0]);
  });

  test("keeps clear of a window that floats over it", () => {
    const free: Free = [-1, 0.3, -1, 1];
    const view = frame(talk, { ...lens, free });
    for (const { at } of talk.points) expect(isIn(seen(view, at), free)).toBe(true);
  });

  test("goes to the side from which nothing is in the way", () => {
    const view = frame({ ...talk, isBlocked: (from) => from[0] > 0 }, lens);
    expect(view.eye[0]).toBeLessThan(0);
  });

  test("knows that a view of the empty floor is worth less", () => {
    const good = frame(talk, lens);
    const target: Triple = [6, -9, 0];
    const floor = { eye: good.eye, target };
    expect(worth(floor, lens, talk)).toBeLessThan(worth(good, lens, talk) * 0.6);
  });
});
