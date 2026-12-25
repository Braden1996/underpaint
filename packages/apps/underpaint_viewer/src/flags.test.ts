import { expect, test } from "bun:test";

import { flagsOf } from "./flags.ts";

interface Seen {
  id: string;
  sights: { start: number; end: number }[];
}

const seen = (id: string, ...sights: readonly (readonly [number, number])[]): Seen => ({
  id,
  sights: sights.map(([start, end]) => ({ start, end })),
});

test("a line of everybody is cut where somebody comes or goes", () => {
  const all = [seen("wren", [0, 4], [6, 8]), seen("osric", [2, 5]), seen("later", [20, 30])];
  const flags = flagsOf(all, [1, 10]).map(({ start, end, there }) => [start, end, there.map(({ id }) => id).join(" ")]);
  expect(flags).toEqual([
    [1, 2, "wren"],
    [2, 4, "wren osric"],
    [4, 5, "osric"],
    [6, 8, "wren"],
  ]);
});

test("a cut between two shots that show the same people is no edge", () => {
  expect(flagsOf([seen("wren", [0, 2], [2, 4])], [0, 4])).toHaveLength(1);
});
