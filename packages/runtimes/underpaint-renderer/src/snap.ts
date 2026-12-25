/** A second that a line under the pointer jumps to, and whether it did. */
export interface Snapped {
  time: number;
  is: boolean;
}

/** The nearest of these seconds, when it is no further away than `reach`. Otherwise the second itself. */
export const snap = (time: number, marks: readonly number[], reach: number): Snapped => {
  const near = marks.reduce<number | undefined>(
    (best, mark) => (best === undefined || Math.abs(mark - time) < Math.abs(best - time) ? mark : best),
    undefined,
  );
  return near !== undefined && Math.abs(near - time) <= reach ? { time: near, is: true } : { time, is: false };
};
