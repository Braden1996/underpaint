import { expect, test } from "bun:test";

import { count, near } from "./words.ts";

test("one scene is one scene", () => {
  expect([count(0), count(1), count(2)]).toEqual(["0 scenes", "1 scene", "2 scenes"]);
});

test("a path is cut at its start, on every system", () => {
  expect(near("/Users/ada/films/gate")).toBe("…/films/gate");
  expect(near(String.raw`C:\Users\ada\gate`)).toBe("…/ada/gate");
  expect(near("/gate")).toBe("/gate");
});
