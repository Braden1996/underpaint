import { type Finding, FINDINGS } from "../scenes/faults.ts";

/** What a picture of a fault is marked with, on a picture of 1280 by 536. */
interface Mark {
  readonly label: string;
  readonly at: readonly [number, number];
  /** Left, top, width and height of the box round what is wrong. */
  readonly box?: readonly [number, number, number, number];
}

export interface Stop extends Mark {
  readonly title: string;
  readonly repaired: string;
  readonly rule: string;
  /** The words of the check itself. */
  readonly message: string;
  readonly fix: string;
}

const LIST: readonly (Mark & Pick<Stop, "repaired" | "title"> & { readonly rule: Finding["rule"] })[] = [
  {
    rule: "walk-through",
    title: "Walks through a crate",
    repaired: "Ruth goes round it.",
    label: "Inside the crate",
    at: [575, 52],
    box: [608, 98, 150, 230],
  },
  {
    rule: "hidden-subject",
    title: "A house in the way",
    repaired: "The camera moves out into the street.",
    label: "Ruth is behind this",
    at: [500, 236],
    box: [470, 24, 330, 490],
  },
  {
    rule: "crosses-line",
    title: "Crosses the line",
    repaired: "Both cameras stay on one side of them.",
    label: "He was on the right",
    at: [310, 34],
    box: [4, 4, 286, 528],
  },
  {
    rule: "out-of-picture",
    title: "Misses the subject",
    repaired: "The strongbox is in the picture.",
    label: "The strongbox is below",
    at: [500, 300],
    box: [500, 360, 300, 300],
  },
];

/** The faults that the page goes through. */
export const STOPS: readonly Stop[] = LIST.map((stop) => {
  const finding = FINDINGS.find((one) => one.rule === stop.rule);
  if (finding === undefined) {
    throw new Error(`The check has no finding for ${stop.rule}`);
  }
  return Object.assign({ message: finding.message, fix: finding.fix }, stop);
});
