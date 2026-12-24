import { describe, expect, test } from "bun:test";

import { share } from "./share.ts";

const even = (...rows: number[]): { rows: number; weight: number }[] => rows.map((one) => ({ rows: one, weight: 1 }));

describe("the height of the sidebar", () => {
  test("is enough when everything fits", () => {
    expect(share(40, even(4, 10, 6))).toEqual([4, 10, 6]);
  });

  test("goes to large groups when small ones leave some", () => {
    expect(share(20, even(2, 50, 50))).toEqual([2, 9, 9]);
  });

  test("goes to a heavier group first", () => {
    expect(
      share(18, [
        { rows: 50, weight: 2 },
        { rows: 50, weight: 1 },
      ]),
    ).toEqual([12, 6]);
  });

  test("never leaves a group with less than three rows", () => {
    expect(share(4, even(20, 2, 20))).toEqual([3, 2, 3]);
  });
});
