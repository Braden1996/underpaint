/** Something that lasts for a while, or for a moment. */
interface Timed {
  start: number;
  end?: number;
}

/** The same with its line in their track and the seconds that its words may fill. */
export interface Laid<What extends Timed> {
  what: What;
  lane: number;
  room: number;
}

/** Seconds that the words of a moment may fill, when nothing comes after it. */
const WORDS = 2.4;
/** The least that a clip gets, or nobody can hit it. */
const LEAST = 0.7;

/** Puts what overlaps on lines below each other, on as few as it takes. */
export const lay = <What extends Timed>(all: readonly What[], total: number): Laid<What>[] => {
  const ends: number[] = [];
  const laid = all
    .toSorted((a, b) => a.start - b.start)
    .map((what) => {
      const free = ends.findIndex((end) => end <= what.start + 0.02);
      const lane = free < 0 ? ends.length : free;
      ends[lane] = Math.max(what.end ?? 0, what.start + LEAST);
      return { what, lane };
    });
  return laid.map(({ what, lane }, index) => {
    const next = laid.slice(index + 1).find((one) => one.lane === lane)?.what.start ?? total;
    const wanted = what.end === undefined ? WORDS : what.end - what.start;
    return { what, lane, room: Math.min(next - what.start, Math.max(LEAST, wanted)) };
  });
};
