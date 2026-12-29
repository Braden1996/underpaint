import { expect, test } from "bun:test";

import { dice, gather, stroll } from "./people.ts";

test("people stroll about, stay near their place and never stand in each other", () => {
  const roll = dice(41);
  const extras = gather(roll);
  const starts = extras.map(({ x, y }) => [x, y] as const);
  let nearest = Infinity;
  for (let step = 0; step < 60 * 40; step += 1) {
    stroll(extras, 1 / 60, roll);
    if (step > 120 && step % 30 === 0) {
      for (const one of extras) {
        for (const other of extras) {
          nearest = one === other ? nearest : Math.min(nearest, Math.hypot(one.x - other.x, one.y - other.y));
        }
      }
    }
  }
  expect(nearest).toBeGreaterThan(0.36);
  const moved = extras.filter(({ x, y }, index) => {
    const [from = 0, to = 0] = starts.at(index) ?? [];
    return Math.hypot(x - from, y - to) > 0.1;
  });
  expect(moved.length).toBeGreaterThan(extras.length / 2);
  for (const { x, y, home } of extras) {
    expect(Math.hypot(x - home[0], y - home[1])).toBeLessThan(2.5);
  }
}, 60_000);
