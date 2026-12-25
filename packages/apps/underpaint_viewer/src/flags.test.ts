import { expect, test } from "bun:test";

import { flagsOf } from "./flags.ts";
import type { Subject } from "./movie.ts";

const seen = (id: string, ...sights: readonly (readonly [number, number])[]): Subject =>
  ({ id, sights: sights.map(([start, end]) => ({ of: id, start, end })) }) as unknown as Subject;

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
