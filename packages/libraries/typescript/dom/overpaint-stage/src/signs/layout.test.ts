import { describe, expect, test } from "bun:test";
import { splitSentenceIntoBalancedLines, splitWordsIntoBalancedLines } from "./layout.ts";

describe("captions", () => {
  test("use as few lines as fit, and even ones", () => {
    expect(splitWordsIntoBalancedLines([100, 100, 100], 10, 400)).toEqual([3]);
    expect(splitWordsIntoBalancedLines([100, 100, 100, 100], 10, 350)).toEqual([2, 2]);
  });
  test("do not leave the first word on its own", () => {
    expect(splitWordsIntoBalancedLines([150, 140, 130], 10, 300)).toEqual([2, 1]);
  });
  test("refuse what cannot be set", () => {
    expect(splitWordsIntoBalancedLines([500], 10, 400)).toBeUndefined();
    expect(splitWordsIntoBalancedLines([300, 300, 300, 300], 10, 400)).toBeUndefined();
  });
});

const measure = (text: string): number => text.length;

describe("notes", () => {
  const fact = "The wall that falls in this scene weighs two tons and has one window.";
  test("stand in even lines and keep every word", () => {
    const rows = splitSentenceIntoBalancedLines(fact, 30, measure) ?? [];
    expect(rows.join(" ")).toBe(fact);
    expect(rows).toHaveLength(3);
    expect(Math.max(...rows.map(measure)) - Math.min(...rows.map(measure))).toBeLessThan(8);
  });
  test("refuse a fourth line", () => {
    expect(splitSentenceIntoBalancedLines(fact, 18, measure)).toBeUndefined();
  });
});
