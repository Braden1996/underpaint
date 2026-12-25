import { expect, test } from "bun:test";

import { clamp, mix, smooth } from "./share.ts";

test("a share stays between its ends", () => {
  expect([clamp(-1), clamp(0.4), clamp(7), clamp(5, 2, 4)]).toEqual([0, 0.4, 1, 4]);
});

test("a soft move starts and ends where it should, and is half way in the middle", () => {
  expect([smooth(0), smooth(0.5), smooth(1)]).toEqual([0, 0.5, 1]);
  expect(mix(10, 20, 0.25)).toBe(12.5);
});
