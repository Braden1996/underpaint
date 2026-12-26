/** The three looks of the opening, from the plainest to the finished one. Their numbers are where they stand on the slider. */
export const LOOKS = ["blobs", "detailed", "cinematic"] as const;

/**
 * Which look stands behind the glass, and which one is seen through it. The glass is always one look further, or two. So the
 * stage goes from 0 to 1, the glass from 1 to 2, and there are three pairs.
 */
export interface Pair {
  readonly stage: number;
  readonly glass: number;
}

export type Handle = keyof Pair;

/** The three pairs, in the order in which the opening shows them by itself. */
export const PAIRS: readonly [Pair, Pair, Pair] = [
  { stage: 0, glass: 2 },
  { stage: 1, glass: 2 },
  { stage: 0, glass: 1 },
];

const within = (value: number, from: number, to: number): number => Math.min(to, Math.max(from, value));

/** The pair after one handle was pulled somewhere. It pushes the other one along before both would show the same look. */
export function pulled(pair: Pair, handle: Handle, to: number): Pair {
  if (handle === "stage") {
    const stage = within(to, 0, 1);
    return { stage, glass: Math.max(pair.glass, stage + 1) };
  }
  const glass = within(to, 1, 2);
  return { stage: Math.min(pair.stage, glass - 1), glass };
}

/** The pair after somebody pressed the name of a look. The outer two have one handle each. Detailed takes the stage first, and then the glass. */
export function pressed(pair: Pair, look: number): Pair {
  if (look === 1) {
    return pair.stage < 1 ? pulled(pair, "stage", 1) : pulled(pair, "glass", 1);
  }
  return pulled(pair, look === 0 ? "stage" : "glass", look);
}

/** The name of the look that is nearest to a place on the slider. */
export function lookAt(place: number): string {
  return LOOKS[Math.round(place)] ?? LOOKS[0];
}
