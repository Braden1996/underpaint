import { Actor } from "./actor.ts";
import type { Blur, Detail, Expect, Performer, Prop, Scene, Shot, Side, Sound } from "./schema.ts";
import { nameOf, round } from "./stage.ts";
import type { Named } from "./stage.ts";

export { Actor, actor, played, spoken, together } from "./actor.ts";
export { asOne, cause, fallTime, tipping } from "./causes.ts";
export type { Passage, Tipping } from "./causes.ts";
export { character, chosen, extras, movie, sequence, set, thing, tried } from "./library.ts";
export type { Kept } from "./library.ts";
export { beast, keys, part, soft, way } from "./moving.ts";
export type { Beast } from "./moving.ts";
export { bearing, beside, held, prop, reachable, room, table, toward, wall } from "./stage.ts";
export type { Beside, Gap, Named, Place, Spot, Wall } from "./stage.ts";

/** How long a shot lasts: some `seconds`, or `until` a second of the story. */
type Length = { seconds: number; until?: never } | { until: number; seconds?: never };

type Framing = Omit<Shot, "from" | "seconds" | "of" | "over" | "toward" | "without"> & {
  of: Named;
  over?: Named;
  toward?: Named;
  without?: Named[];
  /** Without it, the shot starts where the last one ends. */
  from?: number;
};

/** One shot. It lasts for some `seconds`, or `until` a second of the story: `until: osric.now`. */
export type Take = Framing & Length;

/** Shots one after the other, so that the clock never jumps by accident. */
export function cut(...takes: Take[]): Shot[] {
  const shots: Shot[] = [];
  let clock = 0;
  for (const { from: start, seconds, until, of, over, toward, without, ...rest } of takes) {
    const from = start ?? clock;
    const long = round(seconds ?? until - from);
    if (long <= 0) throw new Error(`shot "${rest.id}" ends at ${until}, before it starts at ${from}`);
    clock = round(from + long);
    shots.push({
      ...rest,
      from,
      seconds: long,
      of: nameOf(of),
      ...(over && { over: nameOf(over) }),
      ...(toward && { toward: nameOf(toward) }),
      ...(without && { without: without.map(nameOf) }),
    });
  }
  return shots;
}

/** The next whole second. Video models make films of whole seconds: `until: whole(osric.now)`. */
export function whole(time: number): number {
  return Math.ceil(round(time));
}

/** A shot without what `between` works out for it. */
type Rest = Omit<Framing, "of" | "over" | "side" | "toward"> & Length;

/**
 * Two people, filmed from one side of the line between them, so that they never swap places at a
 * cut. The camera stays on the `side` of the first one, as that person sees it when they look at the other. It holds
 * wherever the two happen to look.
 */
export function between(one: Named, other: Named, side: "left" | "right" = "right") {
  const hand = (who: Named): "left" | "right" => {
    if (nameOf(who) === nameOf(one)) return side;
    return side === "left" ? "right" : "left";
  };
  const facing = (who: Named): Side => `front ${hand(who)}`;
  const partner = (who: Named): Named => (nameOf(who) === nameOf(one) ? other : one);
  return {
    /** Both of them, from the side. */
    both: (take: Rest): Take => ({ ...take, of: one, toward: other, side }),
    /** The face of one of them, over the shoulder of the other. */
    over: (who: Named, take: Rest): Take => ({ ...take, of: who, over: partner(who), side: facing(who) }),
    /** One of them, from the front. */
    single: (who: Named, take: Rest): Take => ({ ...take, of: who, toward: partner(who), side: facing(who) }),
  };
}

/**
 * One sound. Take its times from the script, so that it moves along with it:
 * `sound("coins land on the table", { start: osric.now, of: oak, like: ["coins"] })`.
 */
export function sound(caption: string, how: Omit<Sound, "caption" | "of"> & { of?: Named }): Sound {
  const { of, ...rest } = how;
  return { caption, ...rest, ...(of && { of: nameOf(of) }) };
}

/**
 * A moment that the guide film shows out of focus, so that the video model works out the detail from `does`. Name the
 * people and props that go soft as one group, or take `"all"` for the whole picture. Layers may overlap:
 * `blur([mara, tom], 4.8, 6.8, "they run along the wall, feet on the wallpaper")`, and
 * `blur("all", 5.3, 5.9, "the corridor turns on its side", { amount: 0.4 })`.
 */
export function blur(
  of: Named | Named[],
  start: number,
  end: number,
  does: string,
  how: Pick<Blur, "amount" | "ease" | "head" | "tall" | "shot"> = {},
): Blur {
  const names = of === "all" ? [] : [of].flat().map(nameOf);
  return { ...(names.length > 0 && { of: names }), start: round(start), end: round(end), does, ...how };
}

/**
 * How much the guide film shows of somebody, where that is not left to Underpaint: the shape, and apart from it the blur.
 * Name people, or take `"all"`, and put it into the `guide` of the scene:
 * `shows([mara, tom], { shape: "box", shot: "leap" })`, and `shows(mara, { shape: "blob", blur: 0, why: "her look tells it" })`.
 */
export function shows(of: Named | Named[], how: Omit<Detail, "of">): Detail {
  const names = of === "all" ? [] : [of].flat().map(nameOf);
  return { ...(names.length > 0 && { of: names }), ...how };
}

/** Everything that a scene can hold. Lists may hold lists, so that `...wall(…)` needs no dots. */
export type Script = Omit<Scene, "version" | "fps" | "cast" | "props" | "place"> & {
  fps?: number;
  /** A set of the library: `place: shop.as("night")`. */
  place?: string | { readonly is: string };
  cast?: (Performer | Actor)[];
  props?: (Prop | Prop[])[];
  expect?: Expect[];
};

/** The scene, as the file that `underpaint` reads. */
export function scene(script: Script): Scene {
  const cast = (script.cast ?? []).map((person) => (person instanceof Actor ? person.script() : person));
  const { place, ...rest } = script;
  const set = typeof place === "object" ? place.is : place;
  return { version: 1, fps: 24, ...rest, ...(set && { place: set }), cast, props: (script.props ?? []).flat() };
}
