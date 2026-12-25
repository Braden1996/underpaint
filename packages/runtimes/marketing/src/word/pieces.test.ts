import { expect, test } from "bun:test";

import { MADE, noLumps, PIECES, throwLumps } from "./pieces.ts";

const fours = (list: Float32Array): number[][] =>
  PIECES.map((_, index) => Array.from(list.subarray(index * 4, index * 4 + 4)));

const at = (passed: number): { ball: number[][]; form: number[][] } => {
  const lumps = noLumps();
  throwLumps(lumps, passed);
  return { ball: fours(lumps.balls), form: fours(lumps.forms) };
};

test("nothing is on the table before the first throw", () => {
  expect(at(-1).ball.every(([, , , size]) => size === 0)).toBe(true);
});

test("every lump is its letter when the word is made", () => {
  expect(at(MADE).form.every(([formed]) => formed === 1)).toBe(true);
});

test("no lump sinks into the table", () => {
  for (let passed = 0; passed < MADE; passed += 0.02) {
    const { ball } = at(passed);
    expect(ball.every(([, , high = 0, size = 0]) => high >= size * 0.5)).toBe(true);
  }
});
