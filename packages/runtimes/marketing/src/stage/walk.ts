import data from "./walk.json";

/** Moments in each second of the walk. */
const RATE = 12;

/** The second at which both people stand on their marks. The finished pictures are made to match it. */
export const ON_THE_MARK = 5.2;

/** One person: how tall they are, how thick their neck, skull and nose are, and where the ends of their solids are at each moment. */
export interface Track {
  readonly tall: number;
  readonly thick: readonly number[];
  readonly moments: readonly (readonly number[])[];
}

/** Red, and then Blue, as Underpaint moves them. */
export const TRACKS: readonly Track[] = data.h.map((tall, index) => ({
  tall,
  thick: data.r.at(index) ?? [],
  moments: data.p.at(index) ?? [],
}));

/** Where a row of numbers is at a second, evenly between the two moments beside it. */
export function between(rows: readonly (readonly number[])[], second: number): number[] {
  const place = Math.min(rows.length - 1, Math.max(0, second * RATE));
  const before = Math.floor(place);
  const from = rows.at(before) ?? [];
  const to = rows.at(Math.min(rows.length - 1, before + 1)) ?? from;
  return from.map((value, index) => value + ((to.at(index) ?? value) - value) * (place - before));
}

/** The film camera at a second. */
export interface Lens {
  readonly eye: readonly [number, number, number];
  readonly at: readonly [number, number, number];
  /** In millimetres, on a picture 36 mm wide. */
  readonly long: number;
}

export function lensAt(second: number): Lens {
  const [x = 0, y = 0, z = 0, dx = 0, dy = 0, dz = 0, long = 35] = between(data.cam, second);
  return { eye: [x, y, z], at: [x + dx, y + dy, z + dz], long };
}
