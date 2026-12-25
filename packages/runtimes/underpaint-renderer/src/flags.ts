import type { Subject } from "./movie.ts";
import type { Stretch } from "./player.ts";

/** A stretch in which the same ones are in the picture all the time. */
interface Flag<One = Subject> {
  start: number;
  end: number;
  there: One[];
}

/** Somebody, or something, with the stretches in which the picture shows them. */
interface Seen {
  sights: readonly { start: number; end: number }[];
}

/** Seconds below which two edges are one. */
const SAME = 0.05;

/** Cuts a stretch of film wherever somebody of these comes into the picture or leaves it. */
export const flagsOf = <One extends Seen>(all: readonly One[], [from, to]: Stretch): Flag<One>[] => {
  const sights = all.flatMap(({ sights: own }) => own).filter(({ start, end }) => start < to && end > from);
  const edges = [...new Set(sights.flatMap(({ start, end }) => [Math.max(from, start), Math.min(to, end)]))].toSorted(
    (one, other) => one - other,
  );
  const flags: Flag<One>[] = [];
  let start = edges.at(0) ?? from;
  for (const end of edges) {
    if (end - start < SAME) continue;
    const middle = (start + end) / 2;
    const there = all.filter(({ sights: own }) => own.some((one) => middle >= one.start && middle < one.end));
    const last = flags.at(-1);
    const isSame =
      last?.end === start && last.there.length === there.length && last.there.every((one) => there.includes(one));
    if (isSame) last.end = end;
    else if (there.length > 0) flags.push({ start, end, there });
    start = end;
  }
  return flags;
};
