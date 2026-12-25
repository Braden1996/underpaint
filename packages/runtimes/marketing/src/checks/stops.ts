import { frameOf } from "./frames.ts";
import { type Finding, FINDINGS } from "../scenes/faults.ts";

/** What a picture of a fault is marked with, on a picture of 1280 by 536. */
interface Mark {
  readonly label: string;
  readonly at: readonly [number, number];
  /** Left, top, width and height of the box round what is wrong. */
  readonly box?: readonly [number, number, number, number];
  readonly path?: string;
}

export interface Stop extends Mark {
  readonly title: string;
  readonly repaired: string;
  /** The words of the check itself. */
  readonly message: string;
  readonly fix: string;
  /** The addresses of the frame with the fault, and of the same second once it is repaired. */
  readonly broken: string;
  readonly good: string;
}

const LIST: readonly (Mark & Pick<Stop, "repaired" | "title"> & { readonly rule: Finding["rule"] })[] = [
  {
    rule: "walk-through",
    title: "Mara walks into the cart",
    repaired: "She walks round it now.",
    label: "Inside a solid block",
    at: [440, 92],
    box: [388, 140, 330, 262],
  },
  {
    rule: "camera-blocked",
    title: "The camera is inside a wall",
    repaired: "It films from the back right now.",
    label: "Nothing here but stone",
    at: [530, 262],
  },
  {
    rule: "crosses-line",
    title: "The cut crosses the line",
    repaired: "The camera stays on one side of them, so nobody swaps places.",
    label: "Now on the other side",
    at: [654, 150],
    path: "M640 20V516",
  },
  {
    rule: "hidden-subject",
    title: "The guard hides the lantern",
    repaired: "From the front right, the lantern fills the picture.",
    label: "The lantern is behind this",
    at: [596, 284],
    box: [590, 330, 110, 110],
  },
  {
    rule: "time-jump",
    title: "Half a second goes missing",
    repaired: "The clock runs straight through the cut.",
    label: "The clock skips at this cut",
    at: [40, 40],
  },
];

/** The faults that the page goes through. */
export const STOPS: readonly Stop[] = LIST.map((stop) => {
  const finding = FINDINGS.find((one) => one.rule === stop.rule);
  if (finding === undefined) {
    throw new Error(`The check has no finding for ${stop.rule}`);
  }
  const { message, fix, second } = finding;
  return Object.assign({ message, fix, broken: frameOf("broken", second), good: frameOf("repaired", second) }, stop);
});
