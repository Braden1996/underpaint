import { clamp, mix } from "../lib/share.ts";

/** A place and a size, in pixels of the page. */
export interface Rect {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

/** One body of glass: the bar, and the sheet that pours out of its end. Both end at the same side, so it is one straight edge. */
export interface Drop {
  readonly bar: Rect;
  /** It begins at the top of the bar, and only what is below the bar can be told from it. */
  readonly sheet: Rect & { readonly round: number };
  /** The radius of the round shoulder where the sheet leaves the bar. */
  readonly join: number;
}

/** How wide the glass is that first comes out of the bar, in pixels. */
const FIRST = 64;
const JOIN = 20;

/** How much of the glass is there: none on the bare bar, and all of it soon after. */
export const brightAt = (high: number): number => clamp(high / 0.12);

/**
 * The glass on the way from the bar to the open menu. `wide` and `high` go from 0 to 1, and a little further when a spring
 * moves them. At 0 the sheet is the round end of the bar itself, so it comes out of the bar and not from under it.
 */
export function dropAt(bar: Rect, sheet: Rect, wide: number, high: number): Drop {
  const end = bar.left + bar.width;
  const width = Math.max(bar.height, mix(FIRST, end - sheet.left, wide));
  const deep = Math.max(0, high) * (sheet.top + sheet.height - bar.top - bar.height);
  return {
    bar,
    sheet: { left: end - width, top: bar.top, width, height: bar.height + deep, round: bar.height / 2 },
    join: Math.min(JOIN, deep / 2),
  };
}

/** The drop's sheet as a `clip-path` for an element that stands where the sheet will be. */
export function insetOf(sheet: Rect, { sheet: { left, top, width, height, round } }: Drop): string {
  const sides = [
    top - sheet.top,
    sheet.left + sheet.width - left - width,
    sheet.top + sheet.height - top - height,
    left - sheet.left,
  ];
  return `inset(${sides.map((side) => `${side.toFixed(1)}px`).join(" ")} round ${round.toFixed(1)}px)`;
}
