import { describe, expect, test } from "bun:test";

import { snap } from "./snap.ts";

describe("a line under the pointer", () => {
  test("jumps to a key frame that is near", () => {
    expect(snap(4.9, [1, 5, 9], 0.2)).toEqual({ time: 5, is: true });
  });

  test("takes the nearer of two", () => {
    expect(snap(5.3, [5, 5.4], 1)).toEqual({ time: 5.4, is: true });
  });

  test("stays where it is when none is near", () => {
    expect(snap(3, [1, 5], 0.5)).toEqual({ time: 3, is: false });
    expect(snap(3, [], 0.5)).toEqual({ time: 3, is: false });
  });
});
