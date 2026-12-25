import { expect, test } from "bun:test";

import { isHello, isHomeAnswer, isOpeningAnswer, isTell } from "./messages.ts";

const movie = { folder: "/films/gate", title: "Gate", scenes: 2, poster: null };

test("a page takes the answers that it knows", () => {
  expect(isHello({ system: "macos", theme: "light" })).toBe(true);
  expect(isHomeAnswer({ answer: "about", about: { version: "1.0.0", movies: [movie], update: null } })).toBe(true);
  expect(isOpeningAnswer({ answer: "asks" })).toBe(true);
  expect(isTell({ tell: "full", full: true })).toBe(true);
});

test("a page takes nothing else", () => {
  expect(isHello(undefined)).toBe(false);
  expect(isHello({ system: "macos", theme: "red" })).toBe(false);
  const wrong = { ...movie, scenes: "2" };
  expect(isHomeAnswer({ answer: "about", about: { version: "1.0.0", movies: [wrong], update: null } })).toBe(false);
  expect(isHomeAnswer({ answer: "about" })).toBe(false);
  expect(isOpeningAnswer("asks")).toBe(false);
  expect(isTell({ tell: "full" })).toBe(false);
  expect(isTell(null)).toBe(false);
});
