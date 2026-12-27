import { expect, test } from "bun:test";

import { lookOf, turn } from "./change.ts";
import { type Letter, paint } from "./paint.ts";

const BROKEN = 'const red = actor("red", { at: [1.45, -3.9] });';
const MENDED = 'const red = actor("red", { at: [0, -3.9] });';

test("every letter of a line has one kind", () => {
  const letters = paint(BROKEN);
  const of = (wanted: Letter["kind"]): string =>
    letters.map(({ text, kind }) => (kind === wanted ? text : "")).join("");
  expect(letters.map(({ text }) => text).join("")).toBe(BROKEN);
  expect(of("number")).toBe("1.45-3.9");
  expect(of("name")).toBe("actor");
});

test("only what changed goes and comes, and the rest of the line moves up to it", () => {
  const letters = turn(paint(BROKEN), paint(MENDED));
  const text = (wanted: (letter: (typeof letters)[number]) => boolean): string =>
    letters.map((letter) => (wanted(letter) ? letter.text : "")).join("");
  expect(text(({ to }) => to === undefined)).toBe("1.45");
  expect(text(({ from }) => from === undefined)).toBe("0");
  expect(letters.findLast(({ from, to }) => from !== undefined && to !== undefined)).toMatchObject({
    from: BROKEN.length - 1,
    to: MENDED.length - 1,
  });
});

test("before a change the old line stands there, and long after it the new one", () => {
  const shown = (since: number): string =>
    turn(paint(BROKEN), paint(MENDED))
      .flatMap((letter) => {
        const { column, opacity } = lookOf(letter, since, 0);
        return opacity > 0 ? [{ text: letter.text, column }] : [];
      })
      .toSorted((one, other) => one.column - other.column)
      .map(({ text }) => text)
      .join("");
  expect(shown(0)).toBe(BROKEN);
  expect(shown(9)).toBe(MENDED);
});

test("focus runs along the line, so an early letter is sharper than a late one", () => {
  const [first, last] = [0, 20].map((order) => lookOf({ text: "a", kind: "text", to: order, order }, 0.3, 0));
  expect(first?.blur).toBeLessThan(last?.blur ?? 0);
});
