import { Actor } from "./actor.ts";
import type { Expect, Performer, Prop, Scene, Shot, Side } from "./schema.ts";
import { nameOf, round } from "./stage.ts";
import type { Named } from "./stage.ts";

export { Actor, actor, played, spoken, together } from "./actor.ts";
export { bearing, beside, held, prop, reachable, room, table, toward, wall } from "./stage.ts";
export type { Beside, Gap, Named, Place, Spot, Wall } from "./stage.ts";

/** One shot. It lasts for some `seconds`, or `until` a second of the story: `until: osric.now`. */
export type Take = Omit<Shot, "from" | "seconds" | "of" | "over" | "without"> & {
  of: Named;
  over?: Named;
  without?: Named[];
  /** Without it, the shot starts where the last one ends. */
  from?: number;
} & ({ seconds: number; until?: never } | { until: number; seconds?: never });

/** Shots one after the other, so that the clock never jumps by accident. */
export function cut(...takes: Take[]): Shot[] {
  let clock = 0;
  return takes.map(({ from = clock, seconds, until, of, over, without, ...rest }) => {
    const long = round(seconds ?? until - from);
    if (long <= 0) throw new Error(`shot "${rest.id}" ends at ${until}, before it starts at ${from}`);
    clock = round(from + long);
    return {
      ...rest,
      from,
      seconds: long,
      of: nameOf(of),
      ...(over && { over: nameOf(over) }),
      ...(without && { without: without.map(nameOf) }),
    };
  });
}

/** The next whole second. Video models make films of whole seconds: `until: whole(osric.now)`. */
export function whole(time: number): number {
  return Math.ceil(round(time));
}

/** What `between` works out for a shot. */
type Known = "of" | "over" | "side";
type Rest<T> = T extends unknown ? Omit<T, Known> : never;

/**
 * Two people who face each other, filmed from one side of the line between them, so that they never swap places at a
 * cut. The camera stays on the `side` of the first one, from that person's own point of view.
 */
export function between(one: Named, other: Named, side: "left" | "right" = "right") {
  const hand = (who: Named): "left" | "right" => {
    if (nameOf(who) === nameOf(one)) return side;
    return side === "left" ? "right" : "left";
  };
  const facing = (who: Named): Side => `front ${hand(who)}`;
  return {
    /** Both of them, from the side. */
    both: (take: Rest<Take>): Take => ({ ...take, of: one, side }) as Take,
    /** The face of one of them, over the shoulder of the other. */
    over: (who: Named, take: Rest<Take>): Take =>
      ({ ...take, of: who, over: nameOf(who) === nameOf(one) ? other : one, side: facing(who) }) as Take,
    /** One of them alone. */
    single: (who: Named, take: Rest<Take>): Take => ({ ...take, of: who, side: facing(who) }) as Take,
  };
}

/** Everything that a scene can hold. Lists may hold lists, so that `...wall(…)` needs no dots. */
export type Script = Omit<Scene, "version" | "fps" | "cast" | "props"> & {
  fps?: number;
  cast?: (Performer | Actor)[];
  props?: (Prop | Prop[])[];
  expect?: Expect[];
};

/** The scene, as the file that `underpaint` reads. */
export function scene(script: Script): Scene {
  const cast = (script.cast ?? []).map((person) => (person instanceof Actor ? person.script() : person));
  return { version: 1, fps: 24, ...script, cast, props: (script.props ?? []).flat() };
}
