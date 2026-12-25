import { clamp } from "../lib/share.ts";

/** How wide the picture of the film is, for each pixel of its height. */
const SHAPE = 1280 / 536;
/** Where the higher head is in that picture, from its top. */
const HEAD = 0.17;

/** What the buttons for the films take at the foot of the screen, in pixels. */
const BUTTONS = 88;

export interface Layout {
  readonly width: number;
  readonly height: number;
  /** Where the picture of the film lies: left, top, width and height. It may be larger than the canvas. */
  readonly frame: readonly [number, number, number, number];
  /** Half of how wide and how high the pane is. */
  readonly pane: readonly [number, number];
  /** How high the middle of the pane may rest, so that it stays out of the words. */
  readonly rest: number;
}

/** Puts the picture at the foot of the screen, and lower when a head would come up into the words. */
export function layOut(width: number, height: number, words: number): Layout {
  const isNarrow = width < 900;
  const wide = Math.max(width, height * (isNarrow ? 0.56 : 0.68) * SHAPE);
  const high = wide / SHAPE;
  const left = -clamp(wide * 0.62 - width / 2, 0, wide - width);
  const top = Math.max(height - high, words + 24 - high * HEAD);
  const tall = Math.min(high * (isNarrow ? 0.33 : 0.37), (height - words - 20 - BUTTONS) / 2);
  return {
    width,
    height,
    frame: [left, top, wide, high],
    pane: isNarrow ? [width * 0.3, tall] : [Math.min(230, width * 0.17), tall],
    rest: words + 20 + tall,
  };
}
