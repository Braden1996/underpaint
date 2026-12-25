import { expect, test } from "bun:test";

import { brightAt, dropAt } from "./shape.ts";
import { pulled, rests } from "./spring.ts";

const BUTTON = { left: 300, top: 10, width: 40, height: 40 };
const SHEET = { left: 40, top: 66, width: 300, height: 260 };

test("the glass starts inside its button and ends as the whole sheet", () => {
  const start = dropAt(BUTTON, SHEET, 26, 0, 0);
  expect(start.button.width).toBeLessThan(BUTTON.width);
  expect(brightAt(0)).toBe(0);
  const { left, top, width, height, round } = dropAt(BUTTON, SHEET, 26, 1, 1).sheet;
  expect([left, top, width, height, round]).toEqual([40, 66, 300, 260, 26]);
});

test("a spring goes a little too far and then rests", () => {
  let one = { at: 0, speed: 0 };
  let most = 0;
  for (let frame = 0; frame < 120; frame += 1) {
    one = pulled(one, 1, { pull: 330, drag: 25 }, 1 / 60);
    most = Math.max(most, one.at);
  }
  expect(most).toBeGreaterThan(1);
  expect(rests(one, 1)).toBe(true);
});
