import { codeToTokensBase, type ThemeRegistration } from "shiki";

/** What a piece of code is, which decides its colour. */
export type Kind = "comment" | "keyword" | "name" | "number" | "property" | "quiet" | "string" | "text";

export interface Piece {
  readonly text: string;
  readonly kind: Kind;
}

/** The names that the grammars of editors give to code, for each kind. A later one wins over an earlier one. */
const SCOPES: readonly (readonly [Kind, string[]])[] = [
  ["text", ["source", "variable"]],
  ["quiet", ["punctuation", "meta.brace", "keyword.operator", "storage.type.function.arrow"]],
  ["property", ["variable.other.property", "meta.object-literal.key"]],
  ["keyword", ["keyword", "storage", "keyword.operator.expression", "keyword.operator.spread", "support.type"]],
  ["name", ["entity.name.function", "entity.name.type", "support.function"]],
  ["number", ["constant.numeric", "constant.language"]],
  ["string", ["string", "string punctuation.definition.string"]],
  ["comment", ["comment", "comment punctuation.definition.comment"]],
];

/** Each kind goes through the highlighter as a colour, because that is all that it gives back. */
const colourOf = (index: number): string => `#0000${(index + 16).toString(16)}`;
const KINDS = new Map(SCOPES.map(([kind], index) => [colourOf(index).toUpperCase(), kind]));

const THEME: ThemeRegistration = {
  name: "kinds",
  type: "dark",
  fg: colourOf(0),
  bg: "#000000",
  settings: SCOPES.map(([, scope], index) => ({ scope, settings: { foreground: colourOf(index) } })),
};

/** Splits code into lines, and each line into pieces of one kind. It runs when the site is built. */
export async function highlight(code: string, lang: "json" | "ts"): Promise<readonly (readonly Piece[])[]> {
  const lines = await codeToTokensBase(code, { lang, theme: THEME });
  return lines.map((line) =>
    line.map(({ content, color }) => ({ text: content, kind: KINDS.get(color?.toUpperCase() ?? "") ?? "text" })),
  );
}

/** The pieces between two places of a line. */
export function between(line: readonly Piece[], from: number, to: number): Piece[] {
  const found: Piece[] = [];
  let at = 0;
  for (const { text, kind } of line) {
    const cut = text.slice(Math.max(0, from - at), Math.max(0, to - at));
    if (cut !== "") {
      found.push({ text: cut, kind });
    }
    at += text.length;
  }
  return found;
}
