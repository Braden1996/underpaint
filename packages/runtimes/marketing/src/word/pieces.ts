import { clamp, mix, smooth } from "../lib/share.ts";

/** The middle of a letter, how big a ball its clay makes, and half its box. `pieces.webp` holds them in the same order. */
type Piece = readonly [x: number, y: number, ball: number, wide: number, high: number];

export const PIECES: readonly Piece[] = [
  [-1.725, 0.062, 0.17, 0.225, 0.238],
  [-1.259, -0.002, 0.15, 0.187, 0.179],
  [-0.825, 0.064, 0.165, 0.204, 0.249],
  [-0.384, 0.001, 0.152, 0.197, 0.185],
  [-0.007, 0.005, 0.129, 0.137, 0.182],
  [0.376, -0.052, 0.163, 0.207, 0.23],
  [0.801, -0.004, 0.151, 0.184, 0.175],
  [1.105, 0.07, 0.126, 0.069, 0.246],
  [1.42, 0.002, 0.151, 0.189, 0.183],
  [1.798, 0.045, 0.142, 0.151, 0.231],
];

/** Seconds between two throws, in the air, on the table before a hand is on it, and under the hand. */
const APART = 0.12;
const FLIES = 0.44;
const RESTS = 0.42;
const KNEADED = 1.25;

/** When the last letter is done, in seconds after the first throw. */
export const MADE = APART * PIECES.length + FLIES + RESTS + KNEADED;

/** Always the same for the same lump, from -1 to 1. */
const chance = (lump: number, salt: number): number => {
  const long = Math.sin(lump * 12.9898 + salt * 78.233) * 43758.5453;
  return (long - Math.floor(long)) * 2 - 1;
};

/** Where every lump is and how far it is on its way to its letter, as two lists of fours. */
export interface Lumps {
  /** Its middle and the size of its ball. */
  readonly balls: Float32Array;
  /** How much of the letter there is, how flat the blow made it, how far it has turned, and how near it is to the table. */
  readonly forms: Float32Array;
}

export const noLumps = (): Lumps => ({
  balls: new Float32Array(PIECES.length * 4),
  forms: new Float32Array(PIECES.length * 4),
});

/** Throws the lumps on the table and makes letters of them. `passed` is in seconds after the first throw. */
export function throwLumps({ balls, forms }: Lumps, passed: number): void {
  for (const [index, [x, y, ball]] of PIECES.entries()) {
    const own = passed - APART * (index + 0.45 * chance(index, 1));
    const flown = clamp(own / FLIES);
    const landed = Math.max(0, own - FLIES);
    const formed = smooth(clamp((landed - RESTS) / KNEADED));
    // A throw does not hit the middle of the letter. The hand brings it there.
    const off = 1 - smooth(clamp(formed * 1.6));
    const [restX, restY] = [x + 0.03 * chance(index, 2) * off, y + 0.05 * chance(index, 3) * off];
    const blow = landed > 0 ? 0.16 + 0.26 * Math.exp(-landed * 7) * Math.cos(landed * 21) : -0.12 * flown;
    balls.set(
      [
        mix(x * 0.55 + 0.2 * chance(index, 4), restX, flown),
        mix(-2.3, restY, flown),
        ball * (1 - blow) * 0.95 + 2.1 * (1 - flown * flown),
        own > 0 ? ball : 0,
      ],
      index * 4,
    );
    forms.set([formed, blow, (1 - flown) * 5 + index * 1.7, flown], index * 4);
  }
}
