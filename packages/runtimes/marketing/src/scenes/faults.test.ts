import { expect, test } from "bun:test";

import found from "../data/findings.json";
import { typeset } from "../lib/typeset.ts";
import { FINDINGS } from "./faults.ts";

test("the check finds every fault that the page shows", () => {
  const rules = found.map(({ rule }) => rule);
  for (const { rule, fix } of FINDINGS) {
    expect(rules).toContain(rule);
    expect(fix).not.toBe("");
  }
});

test("words from the terminal become words for a page", () => {
  expect(typeset('nothing is named "guards"')).toBe("Nothing is named “guards”");
  expect(typeset("the subject's other side")).toBe("The subject’s other side");
});
