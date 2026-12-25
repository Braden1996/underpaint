import { describe, expect, test } from "bun:test";
import type { LetterWord } from "./frame.ts";
import { findDiveWordOrFallbackToLast, layoutLetterParagraphs } from "./layout.ts";
import { PAGE_PIXEL_SIZE, paperPresets } from "./sets.ts";

const measureAt100Px = (text: string): number => text.length * 42;
const spokenWords = (text: string): LetterWord[] =>
  text.split(" ").map((word, index) => ({ text: word, from: index, to: index + 1 }));
const oldPaperMargins = paperPresets.old;

describe("a letter", () => {
  test("is set as large as the paper allows and stays inside it", () => {
    const [short, long] = ["Burn this.", "I pray that we are reunited, if even for a moment. ".repeat(6).trim()].map(
      (text) => layoutLetterParagraphs([spokenWords("They know."), spokenWords(text)], oldPaperMargins, measureAt100Px),
    );
    expect(short?.fontSize).toBe(190);
    expect(long?.fontSize).toBeLessThan(120);
    for (const { baselineX, baselineY, width } of long?.words ?? []) {
      expect(baselineX + width).toBeLessThanOrEqual(oldPaperMargins.right * PAGE_PIXEL_SIZE.width);
      expect(baselineY).toBeLessThanOrEqual(oldPaperMargins.bottom * PAGE_PIXEL_SIZE.height);
    }
  });
  test("keeps every word in the order it is read", () => {
    const text = "Meet me at the mine before the lamps go out";
    const { words } = layoutLetterParagraphs([spokenWords(text)], oldPaperMargins, measureAt100Px);
    expect(words.map((word) => word.text).join(" ")).toBe(text);
  });
  test("is refused when it cannot fit", () => {
    expect(() =>
      layoutLetterParagraphs([spokenWords("word ".repeat(900).trim())], oldPaperMargins, measureAt100Px),
    ).toThrow("too long");
  });
  test("can be entered only through a word that it says", () => {
    const { words } = layoutLetterParagraphs(
      [spokenWords("I pray we are reunited, soon.")],
      oldPaperMargins,
      measureAt100Px,
    );
    expect(findDiveWordOrFallbackToLast(words, "Reunited").text).toBe("reunited,");
    expect(findDiveWordOrFallbackToLast(words, undefined).text).toBe("soon.");
    expect(() => findDiveWordOrFallbackToLast(words, "Stormwind")).toThrow("does not say");
  });
});
