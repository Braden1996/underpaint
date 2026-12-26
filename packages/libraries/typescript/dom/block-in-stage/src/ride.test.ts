import { describe, expect, test } from "bun:test";

import { type Rig, seated, seatFor, seatOf } from "./ride.ts";

const north: Rig = { eye: [1, 2, 1.5], ahead: [0, 1, 0] };

describe("a viewer who comes along with the camera", () => {
  test("sits behind it and above it, and looks where it looks", () => {
    const { eye, target } = seated(north, seatFor(4));
    expect(eye[1]).toBeLessThan(2);
    expect(eye[2]).toBeGreaterThan(1.5);
    expect(target[1]).toBeGreaterThan(2);
    expect(target[0]).toBeCloseTo(1);
  });

  test("turns when it turns", () => {
    const { eye } = seated({ eye: [0, 0, 0], ahead: [1, 0, 0] }, seatFor(4));
    expect(eye[0]).toBeLessThan(0);
  });

  test("keeps the seat that they chose", () => {
    const seat = seatOf(north, { eye: [3, 0, 4], target: [1, 5, 1] });
    const again = seated(north, seat);
    expect(again.eye.map((one) => Math.round(one * 100) / 100)).toEqual([3, 0, 4]);
    expect(again.target.map((one) => Math.round(one * 100) / 100)).toEqual([1, 5, 1]);
  });

  test("does not spin when it looks straight down", () => {
    const down = seated({ eye: [0, 0, 3], ahead: [0.001, -0.002, -1] }, seatFor(3));
    expect(down.target[0]).toBeGreaterThan(0.5);
  });
});
