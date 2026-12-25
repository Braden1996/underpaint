import type { Finding } from "../scenes/faults.ts";

/** What a picture of a fault is marked with, on a picture of 1280 by 536. */
export interface Mark {
  readonly label: string;
  readonly at: readonly [number, number];
  /** Left, top, width and height of the box round what is wrong. */
  readonly box?: readonly [number, number, number, number];
  readonly path?: string;
  /** Stripes over the whole picture. */
  readonly isBlind?: boolean;
}

export interface Stop extends Mark {
  readonly rule: Finding["rule"];
  readonly title: string;
  readonly repaired: string;
}

/** The faults that the page goes through, in the order in which they look best. The words of the check itself stand under each. */
export const STOPS: readonly Stop[] = [
  {
    rule: "walk-through",
    title: "Mara walks into the cart.",
    repaired: "She walks round it now.",
    label: "Inside a solid block",
    at: [440, 92],
    box: [388, 140, 330, 262],
  },
  {
    rule: "camera-blocked",
    title: "The camera is inside a wall.",
    repaired: "It films from the back right now.",
    label: "Nothing here but stone",
    at: [530, 180],
    isBlind: true,
  },
  {
    rule: "unknown-name",
    title: "Nobody is called “guards”.",
    repaired: "The scene passes the guard, and not a name. An editor finds that typo first.",
    label: "“guards”? There is one guard",
    at: [540, 330],
    box: [500, 20, 292, 512],
  },
  {
    rule: "crosses-line",
    title: "The cut makes them swap places.",
    repaired: "The camera stays on one side of them.",
    label: "Now on the other side",
    at: [654, 150],
    path: "M640 20V516",
  },
  {
    rule: "hidden-subject",
    title: "The guard stands in front of the lantern.",
    repaired: "From the front right, the lantern fills the picture.",
    label: "The lantern is behind this",
    at: [596, 284],
    box: [590, 330, 110, 110],
  },
];
