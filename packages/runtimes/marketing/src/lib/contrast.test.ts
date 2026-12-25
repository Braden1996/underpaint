import { expect, test } from "bun:test";

import { faintPairs } from "./contrast.ts";

const sheet = (soft: string): string =>
  `:root{--page:#000;--panel:#111111;--raised:#222;--text:#fff;--soft:${soft};--error:#fff;--ready:#fff;--amber:#fff}`;

test("text that can be read passes, and faint text is named", () => {
  expect(faintPairs(sheet("#ccc"))).toEqual([]);
  expect(faintPairs(sheet("#555"))[0]).toStartWith("--soft on --page");
});

test("a colour that is gone stops the build", () => {
  expect(() => faintPairs(":root{--text:#fff}")).toThrow("--page");
});
