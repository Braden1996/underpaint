import crossing from "../../../../../examples/western/crossing.ts?raw";
import standoff from "../../../../../examples/western/standoff.ts?raw";
import streetSource from "../../../../../examples/western/street.ts?raw";
import { highlight, type Piece } from "./highlight.ts";

/** How many lines of a file the editor shows. */
const ROWS = 22;

export interface Line {
  readonly number: number;
  readonly pieces: readonly Piece[];
}

export interface OpenFile {
  readonly name: string;
  readonly lines: readonly Line[];
}

/** A file from the line that holds `start`, without the imports above it. */
async function fileOf(name: string, code: string, start: string): Promise<OpenFile> {
  const from = code.split("\n").findIndex((line) => line.startsWith(start));
  if (from === -1) {
    throw new Error(`examples/western/${name} has no line that starts with ${start}`);
  }
  const lines = await highlight(code);
  return {
    name,
    lines: lines.slice(from, from + ROWS).map((pieces, index) => ({ number: from + index + 1, pieces })),
  };
}

/** The scene that the slider changes, and two files beside it. */
export async function openFiles(): Promise<readonly OpenFile[]> {
  const files = await Promise.all([
    fileOf("crossing.ts", crossing, "/** Metres east"),
    fileOf("street.ts", streetSource, "/** A wooden house"),
    fileOf("standoff.ts", standoff, "// Coverage"),
  ]);
  return files;
}
