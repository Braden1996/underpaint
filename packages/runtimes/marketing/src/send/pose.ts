import { clamp, mix, smooth } from "../lib/share.ts";

/** One moment of the three sheets, for how far the page has been scrolled. */
export interface Pose {
  /** How far the stack is turned, in degrees, and how large it is. */
  readonly turn: number;
  readonly tip: number;
  readonly size: number;
  /** How far the sheets are apart, as a share of their width. */
  readonly apart: number;
  /** How far the last sheet has come forward, from 0 to 1. */
  readonly dive: number;
  /** Which sheet is named: 0, 1 or 2. Before the stack opens it is -1. */
  readonly named: number;
}

const span = (at: number, from: number, to: number): number => smooth(clamp((at - from) / (to - from)));

/** `small` is the size of the open stack. The stack opens, each sheet is named, and then the view goes through the glass into the finished film. */
export function poseAt(at: number, small = 0.55): Pose {
  const open = span(at, 0.06, 0.3);
  const dive = span(at, 0.76, 0.96);
  const turned = open * (1 - dive);
  return {
    turn: turned * -mix(56, 48, clamp((at - 0.3) / 0.46)),
    tip: turned * -4,
    size: mix(1, small, turned),
    apart: open * 0.62,
    dive,
    named: [0.2, 0.42, 0.6].filter((from) => at >= from).length - 1,
  };
}
