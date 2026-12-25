import { expect, test } from "bun:test";

import { linesIn } from "./markdown.ts";

test("the brief reads as a title, heads, names and words", () => {
  const brief = "# Inn\n\n2 scenes.\n\n## Cast\n\n- **Wren** (scene 1): Young.\n  - In scene 2: Old.\n";
  expect(linesIn(brief)).toEqual([
    { kind: "title", words: "Inn" },
    { kind: "text", words: "2 scenes." },
    { kind: "head", words: "Cast" },
    { kind: "item", name: "Wren", words: " (scene 1): Young.", deep: false },
    { kind: "item", words: "In scene 2: Old.", deep: true },
  ]);
});
