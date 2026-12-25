import { expect, test } from "bun:test";

import found from "../data/findings.json";
import { FINDINGS, repair, SWAPS, typeset } from "./faults.ts";

test("swaps that no longer fit the scenes stop the build", () => {
  const swaps = [{ id: "side", around: 'side: "left"', was: '"left"', now: '"right"' }];
  expect(repair('side: "left"', 'side: "right"', swaps)).toBe('side: "right"');
  expect(() => repair('side: "back"', 'side: "right"', swaps)).toThrow("once");
  expect(() => repair('side: "left"', 'side: "front"', swaps)).toThrow("is not");
});

test("every fault that the check finds is shown, and has a swap", () => {
  expect(FINDINGS.map(({ rule }) => rule).toSorted()).toEqual(found.map(({ rule }) => rule).toSorted());
  for (const { swap } of FINDINGS) {
    expect(SWAPS.some(({ id }) => id === swap)).toBe(true);
  }
});

test("words from the terminal become words for a page", () => {
  expect(typeset('nothing is named "guards"')).toBe("Nothing is named “guards”");
  expect(typeset("the subject's other side")).toBe("The subject’s other side");
});
