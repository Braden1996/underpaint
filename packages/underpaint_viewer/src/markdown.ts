/** One line of the brief. The engine writes only these few kinds. */
export type Line =
  | { kind: "title"; words: string }
  | { kind: "head"; words: string }
  | { kind: "text"; words: string }
  /** A name in bold, when it has one, and the words after it. */
  | { kind: "item"; name?: string; words: string; deep: boolean };

const lineOf = (line: string): Line => {
  if (line.startsWith("## ")) return { kind: "head", words: line.slice(3) };
  if (line.startsWith("# ")) return { kind: "title", words: line.slice(2) };
  const item = /^(?<deep> *)- (?:\*\*(?<name>.+?)\*\*)?(?<words>.*)$/u.exec(line)?.groups;
  if (!item) return { kind: "text", words: line };
  return {
    kind: "item",
    words: item["words"] ?? "",
    deep: item["deep"] !== "",
    ...(item["name"] ? { name: item["name"] } : {}),
  };
};

/** The lines of the brief, without the empty ones. */
export const linesIn = (markdown: string): Line[] =>
  markdown
    .split("\n")
    .filter((line) => line.trim() !== "")
    .map(lineOf);
