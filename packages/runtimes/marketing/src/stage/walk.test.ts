import { expect, test } from "bun:test";

import { between, lensAt, ON_THE_MARK, TRACKS } from "./walk.ts";

test("a moment lies evenly between the two beside it", () => {
  expect(
    between(
      [
        [0, 10],
        [12, 20],
      ],
      0.5 / 12,
    ),
  ).toEqual([6, 15]);
});

test("before the start and after the end it stays where it was", () => {
  expect(between([[1], [2]], -3)).toEqual([1]);
  expect(between([[1], [2]], 99)).toEqual([2]);
});

test("Red and Blue both have a place on their marks, and the camera sees them", () => {
  expect(TRACKS.map(({ moments }) => between(moments, ON_THE_MARK).length)).toEqual([24, 24]);
  expect(lensAt(ON_THE_MARK).long).toBeGreaterThan(30);
});
