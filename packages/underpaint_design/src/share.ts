/** Rows that an open group shows at least, however full the sidebar is. */
export const LEAST = 3;

/** An open group of the sidebar. */
export interface Asks {
  /** How many rows it has. */
  rows: number;
  /** How much more than another group it may have, when not all of them fit. */
  weight: number;
}

/**
 * How many rows each group gets. A group never gets more than it has, and what a small one leaves goes to the others, row
 * by row, always to the one that has least for its weight.
 */
export const share = (room: number, all: readonly Asks[]): number[] => {
  const given = all.map(({ rows }) => Math.min(rows, LEAST));
  let left = room - given.reduce((sum, rows) => sum + rows, 0);
  while (left > 0) {
    const open = all.flatMap(({ rows, weight }, index) => {
      const has = given.at(index) ?? 0;
      return has < rows ? [{ index, has, full: has / weight }] : [];
    });
    const next = open.toSorted((one, other) => one.full - other.full).at(0);
    if (!next) break;
    given.splice(next.index, 1, next.has + 1);
    left -= 1;
  }
  return given;
};
