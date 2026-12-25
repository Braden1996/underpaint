/** A second of the film, counted from its first picture. */
export type Second = number;

/** The film that everything lies over. */
export interface Film {
  readonly size: readonly [width: number, height: number];
  readonly seconds: number;
  /** The seconds at which one shot ends and the next one begins. With them the check finds words that a cut breaks. */
  readonly cuts?: readonly Second[];
}

/** How long something is up. */
export interface Span {
  readonly at: Second;
  readonly until: Second;
}

export interface Area {
  readonly left: number;
  readonly top: number;
  readonly width: number;
  readonly height: number;
}

/** A place in the picture in words. It keeps clear of the edges by itself. */
export type Spot = `${"top" | "middle" | "bottom"} ${"left" | "middle" | "right"}`;

/** Where something stands: in words, or its upper left corner in pixels of the film, which may move. */
export type Place =
  | Spot
  | readonly [left: number, top: number]
  | ((time: Second) => readonly [left: number, top: number]);

/** The part of the picture that no player, phone or button of an app covers. */
export function safeArea({ size: [width, height] }: Film): Area {
  if (width >= height) {
    return { left: width * 0.05, top: height * 0.05, width: width * 0.9, height: height * 0.9 };
  }
  // On a phone the app lays its own words over the top and the bottom.
  return { left: width * 0.083, top: height * 0.09, width: width * 0.834, height: height * 0.71 };
}

/** How much of the free room lies before something, for each word of a spot. */
const SHARES: Readonly<Record<string, number>> = { left: 0, top: 0, middle: 0.5, right: 1, bottom: 1 };

/** The upper left corner of something of this size at a second. */
export function cornerOf(
  place: Place,
  film: Film,
  [width, height]: readonly [number, number],
  time: Second,
): readonly [number, number] {
  if (typeof place === "function") {
    return place(time);
  }
  if (typeof place !== "string") {
    return place;
  }
  const safe = safeArea(film);
  const [down = 0, across = 0] = place.split(" ").map((word) => SHARES[word]);
  return [safe.left + (safe.width - width) * across, safe.top + (safe.height - height) * down];
}
