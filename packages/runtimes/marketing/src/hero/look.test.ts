import { describe, expect, test } from "bun:test";

import { lookAt, PAIRS, pressed, pulled } from "./look.ts";

const [BOTH_ENDS, LATE, EARLY] = PAIRS;

describe("the two handles of the opening", () => {
  test("the glass always shows more than the stage behind it", () => {
    for (const pair of PAIRS) {
      for (const to of [0, 0.3, 1, 1.6, 2]) {
        for (const next of [pulled(pair, "stage", to), pulled(pair, "glass", to), pressed(pair, Math.round(to))]) {
          expect(next.glass - next.stage).toBeGreaterThanOrEqual(1);
        }
      }
    }
  });

  test("a handle pushes the other one along", () => {
    expect(pulled(EARLY, "stage", 0.5)).toEqual({ stage: 0.5, glass: 1.5 });
    expect(pulled(LATE, "glass", 1)).toEqual(EARLY);
  });

  test("pressing the names reaches all three pairs", () => {
    expect(pressed(BOTH_ENDS, 1)).toEqual(LATE);
    expect(pressed(LATE, 1)).toEqual(EARLY);
    expect(pressed(EARLY, 2)).toEqual(BOTH_ENDS);
    expect(pressed(LATE, 0)).toEqual(BOTH_ENDS);
  });

  test("a look has the name of the stop beside it", () => {
    expect([0, 0.4, 1.2, 2].map(lookAt)).toEqual(["blobs", "blobs", "detailed", "cinematic"]);
  });
});
