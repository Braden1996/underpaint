import { clamp } from "../lib/share.ts";
import type { Room } from "./bodies.ts";

/** How wide the picture of the film is, for each pixel of its height. */
const SHAPE = 1280 / 536;
/** Where the highest head is in that picture, from its top. */
const HEAD = 0.17;
/** Where most of the film happens, from the left. A narrow screen shows that part. */
const ACTS = 0.47;
/** A screen narrower than this gets fewer and smaller pieces of glass. */
export const NARROW = 900;

export interface Layout {
  readonly width: number;
  readonly height: number;
  /** Where the picture of the film lies: left, top, width and height. It may be larger than the canvas. */
  readonly frame: readonly [number, number, number, number];
  /** Where it lies once somebody has gone into the glass: over the whole screen. */
  readonly inside: readonly [number, number, number, number];
  /** Half of how high the largest piece of glass is. */
  readonly glass: number;
  /** Where the glass may float: under the words. */
  readonly room: Room;
}

/** Puts the picture at the foot of the screen, and lower when a head would come up into the words. */
export function layOut(width: number, height: number, words: number): Layout {
  const isNarrow = width < NARROW;
  const wide = Math.max(width, height * (isNarrow ? 0.56 : 0.68) * SHAPE);
  const high = wide / SHAPE;
  const left = -clamp(wide * ACTS - width / 2, 0, wide - width);
  const top = Math.max(height - high, words + 24 - high * HEAD);
  const full = Math.max(width, height * SHAPE) * 1.04;
  const inside = [
    -clamp(full * ACTS - width / 2, 0, full - width),
    (height - full / SHAPE) / 2,
    full,
    full / SHAPE,
  ] as const;
  const room = [10, words + 14, width - 10, height - 74] as const;
  return {
    width,
    height,
    frame: [left, top, wide, high],
    inside,
    glass: Math.min(230, width * (isNarrow ? 0.25 : 0.14), (room[3] - room[1]) * 0.4),
    room,
  };
}
