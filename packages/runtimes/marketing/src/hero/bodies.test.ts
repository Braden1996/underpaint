import { expect, test } from "bun:test";

import { type Body, type Room, reach, step } from "./bodies.ts";

const ROOM: Room = [0, 0, 1000, 500];

const ball = (x: number, across: number, size = 60): Body => ({
  form: { size: 1, half: [1, 1], corner: 1, points: 3, out: 0 },
  size,
  x,
  y: 250,
  across,
  down: 0,
  turn: 0,
  spin: 0,
  squash: [0, 0],
  back: [0, 0],
  shake: 0,
  isHeld: false,
});

const HOME = [500, 250] as const;

test("two pieces that meet are squashed, and then go apart", () => {
  const [one, two] = [ball(400, 80), ball(560, -80)];
  let flattest = 0;
  for (let at = 0; at < 150; at += 1) {
    step([ball(500, 0, 1), one, two], ROOM, HOME, 1 / 60);
    flattest = Math.min(flattest, one.squash[0]);
  }
  expect(flattest).toBeLessThan(-0.05);
  expect(one.across).toBeLessThan(0);
  expect(two.across).toBeGreaterThan(0);
  expect(Math.abs(one.squash[0])).toBeLessThan(0.02);
});

test("however hard it is thrown, a piece stays in the room", () => {
  const thrown = ball(200, 2600);
  for (let at = 0; at < 900; at += 1) {
    step([ball(500, 0, 80), thrown], ROOM, HOME, 1 / 60);
    expect(thrown.x).toBeGreaterThan(-60);
    expect(thrown.x).toBeLessThan(1060);
  }
});

test("a wide piece reaches further to the side than up", () => {
  const pill: Body = { ...ball(0, 0), form: { size: 1, half: [1, 0.4], corner: 0.4, points: 0, out: 0 } };
  expect(reach(pill, 0)).toBeCloseTo(60);
  expect(reach(pill, Math.PI / 2)).toBeCloseTo(24);
});
