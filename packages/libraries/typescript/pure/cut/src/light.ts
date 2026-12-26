import type { Light } from "./cut.ts";
import type { Piece, Placed } from "./place.ts";

/** What the check has measured of a file. */
export interface Seen {
  readonly size: readonly [width: number, height: number];
  /** Every picture at the rate of the film, made small: three bytes for each point. */
  readonly pictures: readonly Uint8Array[];
  /** How loud it is in LUFS, ten times a second. It is empty when the file has no sound. */
  readonly loud: readonly number[];
}

export type Look = (file: string) => Seen | undefined;

/** A picture of the film with the light that its clip gets. */
export interface Shown {
  readonly points: Uint8Array;
  readonly light: Light;
}

const DARK: Light = [0, 0, 0];

/** The mean of red, green and blue over a picture. */
export function meanOf({ points, light: [red, green, blue] }: Shown): Light {
  const sums = [0, 0, 0];
  for (const [index, value] of points.entries()) {
    sums[index % 3] = (sums[index % 3] ?? 0) + value;
  }
  const count = Math.max(1, points.length / 3);
  const [r = 0, g = 0, b = 0] = sums;
  return [(r / count) * red, (g / count) * green, (b / count) * blue];
}

/** The mean step between the same points of two pictures, from 0 to 255. */
export function apart(one: Shown, two: Shown): number {
  let sum = 0;
  for (const [index, value] of one.points.entries()) {
    const at = index % 3;
    sum += Math.abs(value * (one.light[at] ?? 1) - (two.points[index] ?? 0) * (two.light[at] ?? 1));
  }
  return sum / Math.max(1, one.points.length);
}

/** Every picture of a clip as the film shows it, with those of the better pieces. */
export const shownIn = ({ pieces }: Pick<Placed, "pieces">, look: Look): readonly Shown[] =>
  pieces.flatMap(({ file, first, count, light }: Piece) =>
    (look(file)?.pictures.slice(first, first + count) ?? []).map((points) => ({ points, light })),
  );

const add = ([r, g, b]: Light, [red, green, blue]: Light): Light => [r + red, g + green, b + blue];

/** The mean light of many pictures. */
export function lightOf(shown: readonly Shown[]): Light {
  const [red, green, blue] = shown.map(meanOf).reduce(add, DARK);
  const count = Math.max(1, shown.length);
  return [red / count, green / count, blue / count];
}

/** How bright a colour is to an eye. */
export const brightness = ([red, green, blue]: Light): number => 0.2126 * red + 0.7152 * green + 0.0722 * blue;

/** Red for each blue: more is warmer. */
export const warmth = ([red, , blue]: Light): number => (red + 1) / (blue + 1);

/** A picture with the light that turns one mean into another. */
export const relit = ({ points, light: [red, green, blue] }: Shown, now: Light, wanted: Light): Shown => ({
  points,
  light: [
    (red * (wanted[0] + 1)) / (now[0] + 1),
    (green * (wanted[1] + 1)) / (now[1] + 1),
    (blue * (wanted[2] + 1)) / (now[2] + 1),
  ],
});

const part = (now: number, wanted: number, has: number): string =>
  String(Number((((wanted + 1) / (now + 1)) * has).toFixed(3)));

/** What turns one light into another, on top of the light that a clip gets already. */
export function towards([r, g, b]: Light, [red, green, blue]: Light, [gr, gg, gb]: Light): string {
  return `light: [${part(r, red, gr)}, ${part(g, green, gg)}, ${part(b, blue, gb)}]`;
}
