import type { Second } from "@underpaint/overpaint";

import type { Clip, Cut, Light } from "./cut.ts";

/** Pictures of one file that follow each other. All numbers count pictures at the rate of the film. */
export interface Piece {
  readonly file: string;
  readonly first: number;
  readonly count: number;
  readonly light: Light;
}

/** A clip in the film. */
export interface Placed {
  readonly clip: Clip;
  /** What the check calls it. */
  readonly name: string;
  /** The picture of the film at which it begins. */
  readonly start: number;
  /** The first picture of the take that is shown, and how many are. */
  readonly first: number;
  readonly count: number;
  /** What is seen, with the mended pieces in their places. */
  readonly pieces: readonly Piece[];
}

/** How many pictures a file has at the rate of the film. */
export type Lengths = (file: string) => number;

function piecesOf({ file, light, mends }: Clip, first: number, end: number, rate: number): readonly Piece[] {
  const pieces: Piece[] = [];
  let now = first;
  for (const { file: better, at, until, from } of mends.toSorted((one, two) => one.at - two.at)) {
    const [begins, ends] = [Math.max(now, Math.round(at * rate)), Math.min(end, Math.round(until * rate))];
    if (ends > begins) {
      pieces.push({ file, first: now, count: begins - now, light });
      const skipped = begins - Math.round(at * rate);
      pieces.push({ file: better, first: Math.round(from * rate) + skipped, count: ends - begins, light });
      now = ends;
    }
  }
  pieces.push({ file, first: now, count: end - now, light });
  return pieces.filter(({ count }) => count > 0);
}

/** Puts every clip in its place in the film, picture by picture. */
export function placed({ plan: { rate }, clips }: Cut, lengths: Lengths): readonly Placed[] {
  let start = 0;
  return clips.map((clip, index) => {
    // The first picture of a take that goes on is the last one of the take before.
    const first = Math.round(clip.from * rate) + (clip.goesOn && index > 0 ? 1 : 0);
    const end = clip.until === undefined ? lengths(clip.file) : Math.round(clip.until * rate);
    const count = Math.max(0, end - first);
    const pieces = piecesOf(clip, first, first + count, rate);
    const one = { clip, name: `clip ${index + 1}, ${clip.file.split("/").at(-1)}`, start, first, count, pieces };
    start += count;
    return one;
  });
}

/** The seconds at which somebody sees a cut, for the `cuts` of an overlay. */
export const cutsOf = (film: readonly Placed[], rate: number): readonly Second[] =>
  film.slice(1).flatMap(({ clip, start }) => (clip.goesOn ? [] : [Number((start / rate).toFixed(3))]));
