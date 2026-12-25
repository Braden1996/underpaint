import type { Triple } from "./desk.ts";
import type { Point } from "./framing.ts";

/** Whoever fills less of the picture than this is not large enough to say what a shot is about. */
const LARGE = 0.45;
/** Metres. Nobody can take in more than this from near, so of a tower only this much has to fit into the picture. */
const TALLEST = 4;

/** Somebody on the stage, or the thing that a shot is about. */
export interface Found extends Point {
  id: string;
}

/** What the film camera has in front of it. */
export interface Ahead {
  eye: Triple;
  /** Whom or what the script says that the shot is about, when it is on the stage. */
  of: Found | undefined;
  /** Everybody whom the shot shows, now or later. */
  shown: ReadonlySet<string>;
  /** Whatever is in the middle of the picture. */
  middle: Point;
}

const between = (one: Triple, other: Triple): number =>
  Math.hypot(one[0] - other[0], one[1] - other[1], one[2] - other[2]);

/**
 * What a shot is about: the people who are large in its picture. In a wide shot nobody is, and then it is whom or what
 * the script names, and only without that whatever the camera points at. A shot of a ship may begin at a plank of its
 * hull and fall back to the fight on the pier. A viewer of the stage wants to see the fight, not the inside of the ship.
 */
export const about = (people: readonly Found[], { eye, of, shown, middle }: Ahead): Point[] => {
  if (people.some(({ weight }) => weight >= LARGE)) return [...people];
  if (of && of.tall > TALLEST) {
    const cast = people.filter(({ id }) => shown.has(id));
    if (cast.length > 0) return cast.map(({ at, tall }) => ({ at, tall, weight: LARGE }));
  }
  const main: Point = of
    ? { at: of.at, tall: Math.min(TALLEST, of.tall), weight: LARGE }
    : { ...middle, weight: LARGE };
  // A squirrel at one metre and people at forty do not fit into one picture.
  const reach = Math.max(4, between(eye, main.at) * (of ? 1.5 : 4));
  const others = people.filter(({ id, at }) => id !== of?.id && between(eye, at) < reach);
  return [main, ...others];
};
