import type { Deed } from "./desk.ts";

/** Something somebody does, with its line in their track and the seconds that its words may fill. */
export interface Laid {
  deed: Deed;
  lane: number;
  room: number;
}

/** Seconds that the words of a moment may fill, when nothing comes after it. */
const WORDS = 2.4;
/** The least that a clip gets, or nobody can hit it. */
const LEAST = 0.7;

/** Puts what overlaps on lines below each other, on as few as it takes. */
export const lay = (deeds: readonly Deed[], total: number): Laid[] => {
  const ends: number[] = [];
  const laid = deeds
    .toSorted((a, b) => a.start - b.start)
    .map((deed) => {
      const free = ends.findIndex((end) => end <= deed.start + 0.02);
      const lane = free < 0 ? ends.length : free;
      ends[lane] = Math.max(deed.end ?? 0, deed.start + LEAST);
      return { deed, lane };
    });
  return laid.map(({ deed, lane }, index) => {
    const next = laid.slice(index + 1).find((one) => one.lane === lane)?.deed.start ?? total;
    const wanted = deed.end === undefined ? WORDS : deed.end - deed.start;
    return { deed, lane, room: Math.min(next - deed.start, Math.max(LEAST, wanted)) };
  });
};
