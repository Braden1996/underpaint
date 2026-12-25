import type { Point } from "./take.ts";

/** One movement of a hand. */
export interface Glide {
  readonly from: Point;
  readonly to: Point;
  readonly seconds: number;
}

/** Fitts's law: a hand needs longer for what is far away, and for what is small. */
const REACTS = 0.22;
const PER_BIT = 0.15;
const LONGEST = 1.25;
/** How far a hand leaves the straight line, as a share of the way. */
const BEND = 0.07;
const FARTHEST_BEND = 46;

export function glideTo(from: Point, to: Point, wide: number): Glide {
  const far = Math.hypot(to[0] - from[0], to[1] - from[1]);
  const bits = Math.log2(far / Math.max(wide, 1) + 1);
  return { from, to, seconds: far < 1 ? 0 : Math.min(LONGEST, REACTS + PER_BIT * (1 + bits)) };
}

/** The path that jerks the least. People reach for things on it. */
export const easing = (share: number): number => {
  const at = Math.min(1, Math.max(0, share));
  return at ** 3 * (10 - 15 * at + 6 * at ** 2);
};

export function along({ from, to, seconds }: Glide, time: number): Point {
  const done = seconds > 0 ? easing(time / seconds) : 1;
  const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
  const far = Math.max(1, Math.hypot(dx, dy));
  const aside = (Math.sin(Math.PI * done) * Math.min(BEND * far, FARTHEST_BEND) * (dx >= 0 ? 1 : -1)) / far;
  return [from[0] + dx * done + dy * aside, from[1] + dy * done - dx * aside];
}

export interface Spring {
  readonly value: number;
  readonly speed: number;
}

export const still = (value: number): Spring => ({ value, speed: 0 });

/** A spring that never swings past its end. It is exact for any step, so the rate of the pictures does not change it. */
export function pull({ value, speed }: Spring, target: number, rate: number, seconds: number): Spring {
  const away = value - target;
  const push = speed + rate * away;
  const left = Math.exp(-rate * seconds);
  return { value: target + (away + push * seconds) * left, speed: (speed - rate * push * seconds) * left };
}

/** One spring that pulls another: it starts as softly as it stops. */
export interface Soft {
  readonly lead: Spring;
  readonly follow: Spring;
}

export const soft = (value: number): Soft => ({ lead: still(value), follow: still(value) });

export function ease({ lead, follow }: Soft, target: number, rate: number, seconds: number): Soft {
  const next = pull(lead, target, rate, seconds);
  return { lead: next, follow: pull(follow, next.value, rate, seconds) };
}
