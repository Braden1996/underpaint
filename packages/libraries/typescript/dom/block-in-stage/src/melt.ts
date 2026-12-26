import type { Triple } from "./scene.ts";

/** How square the block is: 2 would be a ball. The renderer has the same number in `melt.rs`. */
const SQUARE = 6;
/** Metres that the edge of a stunt fades on each side, and that of a group at its softest. */
const EDGE = 0.09;
const WIDE = 0.16;
/** How far the whole picture is out of focus at its softest, and how far any edge may fade, as shares of its width. */
const ALL = 0.012;
const MOST = 90 / 1280;
/** Metres above the neck in which the body stops to melt, where the head keeps its form. */
const NECK = 0.05;

/** The block of room that takes the place of a body: where it is, its size, and the way to its right, ahead and up. */
export interface Block {
  /** How much of the block there is, from 0 to 1. The rest is the body. */
  share: number;
  middle: Triple;
  size: Triple;
  /** How high its front end is, as a share of the back. */
  front: number;
  /** How soft its edges are, from 0 to 1. A box can be sharp. */
  soft: number;
  ways: readonly [right: Triple, ahead: Triple, up: Triple];
  /** The neck and the way up from it, where the head keeps its form above a soft body. */
  head?: { neck: Triple; up: Triple };
}

const dot = ([a, b, c]: Triple, [x, y, z]: Triple): number => a * x + b * y + c * z;

const mixed = ([a, b, c]: Triple, [x, y, z]: Triple, share: number): Triple => [
  a + (x - a) * share,
  b + (y - b) * share,
  c + (z - c) * share,
];

/** The block in the numbers of a track, or nothing for somebody who is as they are. */
export const blockOf = (numbers: readonly number[] = []): Block | undefined => {
  const [share = 0, front = 1, soft = 0, ...rest] = numbers;
  if (share <= 0) return undefined;
  const triple = (from: number): Triple => {
    const [x = 0, y = 0, z = 0] = rest.slice(from, from + 3);
    return [x, y, z];
  };
  const head = rest.length > 15 && { head: { neck: triple(15), up: triple(18) } };
  return { share, front, soft, middle: triple(0), size: triple(3), ways: [triple(6), triple(9), triple(12)], ...head };
};

/** Pushes a place of the body out to the block, along its own way from the middle of the body. */
export const pushed = (place: Triple, body: Triple, { share, middle, size, front, ways, head }: Block): Triple => {
  const away: Triple = [place[0] - body[0], place[1] - body[1], place[2] - body[2]];
  const [right, ahead, up] = [dot(away, ways[0]), dot(away, ways[1]), dot(away, ways[2])];
  const [wide, deep, high] = size;
  const power = (value: number, half: number): number => Math.abs(value / half) ** SQUARE;
  const sum = power(right, wide / 2) + power(ahead, deep / 2) + power(up, high / 2);
  const out = 1 / Math.max(1e-9, sum) ** (1 / SQUARE);
  const [x, y] = [right * out, ahead * out];
  const along = Math.min(1, Math.max(0, y / deep + 0.5));
  const z = (up * out + high / 2) * (1 + (front - 1) * along) - high / 2;
  const [r, a, u] = ways;
  const on: Triple = [
    middle[0] + r[0] * x + a[0] * y + u[0] * z,
    middle[1] + r[1] * x + a[1] * y + u[1] * z,
    middle[2] + r[2] * x + a[2] * y + u[2] * z,
  ];
  const above = head ? dot(place, head.up) - dot(head.neck, head.up) : 0;
  return mixed(place, on, share * (1 - Math.min(1, Math.max(0, above / NECK))));
};

/** Things that are out of focus together, and how many metres their edge fades. */
export interface Veil {
  of: ReadonlySet<string>;
  edge: number;
}

/** Every group that is soft now: those of the scene, and everybody who rolls, slides or dives alone. */
export const veilsOf = (
  groups: readonly { of: ReadonlySet<string>; share: number }[],
  loose: ReadonlyMap<string, number>,
): Veil[] => {
  const named = groups.filter(({ of, share }) => share > 0 && of.size > 0);
  const veils = named.map(({ of, share }) => ({ of, edge: WIDE * share }));
  const alone = [...loose].filter(([id, soft]) => soft > 0 && !named.some(({ of }) => of.has(id)));
  return [...veils, ...alone.map(([id, soft]) => ({ of: new Set([id]), edge: EDGE * soft }))];
};

/** How far an edge of so many metres fades, as a share of the width of the picture. `wide` is its width in metres there. */
export const fades = (edge: number, wide: number): number => Math.min(MOST, edge / Math.max(0.01, wide));

/** How far the whole picture is out of focus, as a share of its width. The softest of several counts. */
export const blurred = (shares: readonly number[]): number => Math.max(0, ...shares) * ALL;
