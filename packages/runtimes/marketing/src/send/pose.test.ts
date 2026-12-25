import { expect, test } from "bun:test";

import { poseAt } from "./pose.ts";

test("the stack starts as one flat picture and ends as one", () => {
  expect(poseAt(0)).toEqual({ turn: -0, tip: -0, size: 1, apart: 0, dive: 0, named: -1 });
  const end = poseAt(1);
  expect(end.turn).toBeCloseTo(0);
  expect([end.size, end.dive, end.named]).toEqual([1, 1, 2]);
});

test("every sheet has its turn, in order", () => {
  expect([0.3, 0.5, 0.7].map((at) => poseAt(at).named)).toEqual([0, 1, 2]);
});
