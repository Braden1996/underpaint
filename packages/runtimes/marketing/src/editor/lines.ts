import type { Swap } from "../scenes/faults.ts";
import { between, highlight, type Piece } from "./highlight.ts";

/** A stretch of a line that stays as it is, or one that is wrong until somebody repairs it. */
export type Stretch =
  | { readonly swap: undefined; readonly pieces: readonly Piece[] }
  | { readonly swap: string; readonly pieces: readonly Piece[]; readonly repaired: readonly Piece[] };

export type Line = readonly Stretch[];

interface Place {
  readonly swap: Swap;
  readonly start: number;
}

/** The swaps in one line, from left to right. */
function placesIn(line: string, swaps: readonly Swap[]): Place[] {
  return swaps
    .flatMap((swap) => {
      const around = line.indexOf(swap.around);
      return around === -1 ? [] : [{ swap, start: around + swap.around.indexOf(swap.was) }];
    })
    .toSorted((one, other) => one.start - other.start);
}

const textOf = (line: readonly Piece[]): string => line.map(({ text }) => text).join("");

/** The lines of a file, in colour, in which each swap holds what is wrong and what is right. */
export async function linesOf(code: string, swaps: readonly Swap[]): Promise<readonly Line[]> {
  const repaired = swaps.reduce((text, { around, was, now }) => text.replace(around, around.replace(was, now)), code);
  const [before, after] = await Promise.all([highlight(code, "ts"), highlight(repaired, "ts")]);
  return before.map((line, index) => {
    const good = after[index] ?? [];
    const stretches: Stretch[] = [];
    let [at, ahead] = [0, 0];
    for (const { swap, start } of placesIn(textOf(line), swaps)) {
      stretches.push({ swap: undefined, pieces: between(line, at, start) });
      const from = start + ahead;
      stretches.push({
        swap: swap.id,
        pieces: between(line, start, start + swap.was.length),
        repaired: between(good, from, from + swap.now.length),
      });
      at = start + swap.was.length;
      ahead += swap.now.length - swap.was.length;
    }
    stretches.push({ swap: undefined, pieces: between(line, at, textOf(line).length) });
    return stretches;
  });
}
