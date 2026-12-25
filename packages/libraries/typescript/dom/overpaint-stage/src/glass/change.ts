import type { Letter } from "./paint.ts";
import { arrive, mix, settle, share } from "./time.ts";

/** Seconds that a letter takes to come and to go, and how much later the next one starts. */
interface Pace {
  readonly come: number;
  readonly go: number;
  readonly letter: number;
  readonly line: number;
}

const PACE: Pace = { come: 0.42, go: 0.2, letter: 0.011, line: 0.11 };

/** How far out of focus a letter is before it comes, in pixels. */
const BLUR = 7;
/** Letters that go follow each other faster than those that come: nobody reads them again. */
const HASTE = 0.3;

/** One letter of a line that turns into another line. A letter without `from` comes, and one without `to` goes. */
export interface Turning extends Letter {
  readonly from?: number;
  readonly to?: number;
  /** Its place among the letters that come, or among those that go. */
  readonly order: number;
}

export interface Look {
  readonly column: number;
  readonly opacity: number;
  readonly blur: number;
}

const same = (one: Letter | undefined, other: Letter | undefined): boolean =>
  one !== undefined && one.text === other?.text && one.kind === other.kind;

/** Letters at the start and at the end that both lines have stay. What stands between them is taken away or put in. */
export function turn(from: readonly Letter[], to: readonly Letter[]): readonly Turning[] {
  const most = Math.min(from.length, to.length);
  let head = 0;
  while (head < most && same(from.at(head), to.at(head))) {
    head += 1;
  }
  let tail = 0;
  while (tail < most - head && same(from.at(-1 - tail), to.at(-1 - tail))) {
    tail += 1;
  }
  const moved = to.length - from.length;
  return [
    ...from.map((letter, index): Turning => {
      const stays = index < head || index >= from.length - tail;
      const place = index < head ? index : index + moved;
      return stays ? { ...letter, from: index, to: place, order: 0 } : { ...letter, from: index, order: index - head };
    }),
    ...to
      .slice(head, to.length - tail)
      .map((letter, index): Turning => ({ text: letter.text, kind: letter.kind, to: head + index, order: index })),
  ];
}

/**
 * Where a letter stands and how sharp it is, some seconds into the change. The letters come one after the other, so a
 * wave of focus runs along the line. `line` is how many lines have started before this one.
 */
export function lookOf({ from, to, order }: Turning, since: number, line: number, pace: Pace = PACE): Look {
  const start = line * pace.line + order * pace.letter * (from === undefined ? 1 : HASTE);
  if (from === undefined) {
    const sharp = settle(share(since, start + pace.go / 2, pace.come));
    return { column: to ?? 0, opacity: sharp, blur: BLUR * (1 - sharp) };
  }
  if (to === undefined) {
    const gone = settle(share(since, start, pace.go));
    return { column: from, opacity: 1 - gone, blur: BLUR * gone };
  }
  const way = arrive(share(since, line * pace.line, pace.come * 1.4));
  return { column: mix(from, to, way), opacity: 1, blur: 0 };
}
