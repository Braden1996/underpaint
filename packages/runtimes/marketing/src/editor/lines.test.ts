import { expect, test } from "bun:test";

import type { Piece } from "./highlight.ts";
import { linesOf } from "./lines.ts";

const CODE = 'mara.look("guards").walk([0, 8]);\nguard.wait(2); // here';
const SWAPS = [
  { id: "walk", around: ".walk([0, 8])", was: "[0, 8]", now: "[1, 5], [0, 8]" },
  { id: "name", around: 'look("guards")', was: '"guards"', now: "guard" },
];
const text = (pieces: readonly Piece[]): string => pieces.map((piece) => piece.text).join("");

test("the lines say the broken code, and the repaired code once every swap is made", async () => {
  const lines = await linesOf(CODE, SWAPS);
  const say = (repaired: boolean): string =>
    lines
      .map((line) => line.map((one) => text(repaired && one.swap !== undefined ? one.repaired : one.pieces)).join(""))
      .join("\n");
  expect(say(false)).toBe(CODE);
  expect(say(true)).toBe("mara.look(guard).walk([1, 5], [0, 8]);\nguard.wait(2); // here");
});

test("each piece has the colour of what it is", async () => {
  const pieces = (await linesOf(CODE, SWAPS)).flat().flatMap((one) => one.pieces);
  const kindOf = (word: string): string | undefined => pieces.find((piece) => piece.text.includes(word))?.kind;
  expect(kindOf("guards")).toBe("string");
  expect(kindOf("look")).toBe("name");
  expect(kindOf("8")).toBe("number");
  expect(kindOf("here")).toBe("comment");
});
