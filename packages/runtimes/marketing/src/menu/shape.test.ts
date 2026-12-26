import { expect, test } from "bun:test";

import { brightAt, dropAt } from "./shape.ts";
import { pulled, rests } from "./spring.ts";

const BAR = { left: 40, top: 40, width: 300, height: 52 };
const SHEET = { left: 130, top: 92, width: 210, height: 200 };

test("the glass starts inside its bar and ends as the bar and the whole sheet", () => {
  const start = dropAt(BAR, SHEET, 0, 0);
  expect(start.sheet.top + start.sheet.height).toBe(BAR.top + BAR.height);
  expect(start.join).toBe(0);
  expect(brightAt(0)).toBe(0);
  const { left, top, width, height } = dropAt(BAR, SHEET, 1, 1).sheet;
  expect([left, top, width, height]).toEqual([130, 40, 210, 252]);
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
