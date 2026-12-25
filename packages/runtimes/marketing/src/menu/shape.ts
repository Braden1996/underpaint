import { clamp, mix } from "../lib/share.ts";

/** A place and a size, in pixels of the page. */
export interface Rect {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

/** Two pieces of glass that run together where they come near: a round button, and the sheet that pours out of it. */
export interface Drop {
  readonly button: Rect;
  readonly sheet: Rect & { readonly round: number };
  /** How far apart, in pixels, they still pull at each other. */
  readonly join: number;
}

/** The round glass grows out of the middle of its button in this first part of the way, and goes back into it at the end. */
const GROWS = 0.3;
const LEAST = 0.35;
/** How much of the button the sheet covers before it leaves it. */
const JOIN = 34;

/** How much of the glass is there: none on the bare button, and all of it soon after. */
export const brightAt = (high: number): number => clamp(high / (GROWS * 0.6));

function grown({ left, top, width, height }: Rect, high: number): Rect {
  const by = mix(LEAST, 1, 1 - (1 - clamp(high / GROWS)) ** 2);
  return {
    left: left + (width * (1 - by)) / 2,
    top: top + (height * (1 - by)) / 2,
    width: width * by,
    height: height * by,
  };
}

/**
 * The glass on the way from the button to the sheet. `wide` and `high` go from 0 to 1, and a little further when a spring
 * moves them. The sheet drops first and fills to its width behind that, so it looks like something that pours.
 */
export function dropAt(full: Rect, sheet: Rect, round: number, wide: number, high: number): Drop {
  const button = grown(full, high);
  const width = Math.max(button.width * 0.5, mix(button.width, sheet.width, wide));
  const height = Math.max(button.height * 0.5, mix(button.height, sheet.height, high));
  // Both keep to the side that the button is on.
  const right = mix(button.left + button.width, sheet.left + sheet.width, Math.min(1, wide));
  const top = mix(button.top, sheet.top, high < 1 ? Math.min(1, high * 1.25) : high);
  return {
    button,
    sheet: {
      left: right - width,
      top,
      width,
      height,
      round: Math.min(mix(button.width / 2, round, Math.min(1, high)), width / 2, height / 2),
    },
    join: JOIN * Math.max(0, 1 - high) ** 0.7,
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
