/** What a piece of code is, which decides its colour. */
export type Kind = "comment" | "error" | "good" | "keyword" | "name" | "number" | "quiet" | "string" | "text";

export interface Letter {
  readonly text: string;
  readonly kind: Kind;
}

/** One after the other: the first that fits a place in the code wins. */
const KINDS: readonly (readonly [Kind, RegExp])[] = [
  ["comment", /\/\/.*/y],
  ["string", /"[^"]*"|'[^']*'|`[^`]*`/y],
  ["number", /-?\d+(?:\.\d+)?\b/y],
  ["keyword", /\b(?:await|const|export|false|from|function|if|import|let|new|return|true)\b/y],
  ["name", /[A-Za-z_$][\w$]*(?=\()/y],
  ["text", /[A-Za-z_$][\w$]*|\s+/y],
  ["quiet", /[^\w\s]/y],
];

/** Gives all letters of some words the same kind. */
export const plain = (words: string, kind: Kind): readonly Letter[] =>
  Array.from({ length: words.length }, (_, index) => ({ text: words.charAt(index), kind }));

/** Gives every letter of a line of TypeScript its kind. It is for a few lines on a panel, and no parser. */
export function paint(line: string): readonly Letter[] {
  const letters: Letter[] = [];
  while (letters.length < line.length) {
    const at = letters.length;
    const found = KINDS.map(([kind, shape]) => {
      shape.lastIndex = at;
      return { kind, text: shape.exec(line)?.[0] };
    }).find(({ text }) => text !== undefined);
    const { kind, text = line.charAt(at) } = found ?? { kind: "text" };
    letters.push(...plain(text, kind));
  }
  return letters;
}
