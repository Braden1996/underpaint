import { keys, soft } from "./moving.ts";
import type { Body, Cause, Prop } from "./schema.ts";
import { nameOf, round } from "./stage.ts";
import type { Named, Place } from "./stage.ts";

/** Metres in a second that a second of falling adds. */
const EARTH = 9.81;
/** Seconds that a body needs to notice that the floor is going. */
const NOTICE = 0.15;
/** How hard a body pulls itself upright and how well it brakes, so that it goes a little too far and comes back. */
const [UPRIGHT, BRAKE] = [110, 13];

type When =
  | { at: number; later?: never }
  /** So many seconds after the cause in `after`. */
  | { later: number; after: Cause; at?: never };

type About = When &
  Omit<Cause, "id" | "at" | "after" | "by" | "of" | "answers"> & {
    after?: Cause;
    by?: Named;
    of?: Named;
    /** Everybody who notices it. The check then wants to see each of them do something, and not before it. */
    answers?: Named[];
  };

/**
 * One thing that happens. Keep it in a `const`, and take the seconds of everything that follows from it:
 *
 * `const kick = cause("kick", { at: blue.now, by: blue, of: wedge, push: [2, 1, 0.5], does: "Blue kicks the wedge out", answers: [red] })`,
 * then `prop("slab", { …, body: { until: kick.id, joint: { kind: "rail", along: [0, 0, 1] } } })` and `red.reacts(kick).dive(gap)`.
 */
export function cause(id: string, about: About): Cause {
  const { at, later, after, by, of, answers, ...rest } = about;
  const time = at ?? (after?.at ?? 0) + (later ?? 0);
  if (after && time < after.at) throw new Error(`"${id}" follows from "${after.id}", so it cannot come before it`);
  return {
    id,
    at: round(time),
    ...rest,
    ...(after && { after: after.id }),
    ...(by !== undefined && { by: nameOf(by) }),
    ...(of !== undefined && { of: nameOf(of) }),
    ...(answers && { answers: answers.map(nameOf) }),
  };
}

/** Seconds that something needs to fall this far: a stone door with 2.4 metres to go needs 0.7. */
export function fallTime(metres: number, pull = 1): number {
  return round(Math.sqrt((2 * metres) / (EARTH * pull)));
}

/**
 * Several props as one thing with one weight: `asOne(top, legs, { weight: 30 })`. The first one has the name and the body, and
 * the others stick to it, without the bodies they had. What only stands on it, a vase or a lamp, stays a thing of its own with a body of its own.
 */
export function asOne(whole: Prop, parts: Prop[], body: Partial<Body> = {}): Prop[] {
  if (whole.tilt?.some((lean) => lean !== 0) === true)
    throw new Error(`stand "${whole.id}" upright before you put parts on it`);
  const turn = ((whole.facing ?? 0) * Math.PI) / 180;
  const [cos, sin] = [Math.cos(turn), Math.sin(turn)];
  const stuck = parts.map(({ body: _own, ...one }): Prop => {
    const [east, north] = [one.at[0] - whole.at[0], one.at[1] - whole.at[1]];
    return {
      ...one,
      on: whole.id,
      at: [round(east * cos - north * sin), round(east * sin + north * cos)],
      lift: round((one.lift ?? 0) - (whole.lift ?? 0)),
      facing: round((one.facing ?? 0) - (whole.facing ?? 0)),
    };
  });
  return [{ ...whole, body: { ...whole.body, ...body } }, ...stuck];
}

/** A passage in which gravity turns. */
export interface Passage {
  /** From its middle line to the walls, and from the floor to the ceiling. */
  half: number;
  tall: number;
  /** The bearing it runs along, and a place on its middle line. Without them: north, through `[0, 0]`. */
  along?: number;
  middle?: Place;
  /** Until when somebody stands in it. */
  to: number;
  /** How far from the middle line people go. Without it: 0.8. */
  aside?: number;
}

/** What turns with gravity, and when. */
export interface Tipping {
  /** `on: turn.floor` for everybody in the passage. Their `at` is then right of its `middle`, and ahead. */
  floor: string;
  /** Put them into the `props` of the scene. */
  props: Prop[];
  /** Degrees that gravity has turned: what a camera needs that keeps the ground at the bottom of its picture, `roll: -turn.degrees(t)`. */
  degrees: (time: number) => number;
  /** Degrees that people have turned: 0.15 seconds late, a little too far, and back. */
  lean: (time: number) => number;
}

/**
 * The floor for people in a passage where gravity turns: `const turn = tipping([tips, rights], { half: 2.3, tall: 3.8, to: 10 })`.
 * Things with a `body` need none of this: they fall by themselves. People have legs, and notice it late.
 */
export function tipping(causes: Cause[], how: Passage): Tipping {
  const { half, tall, along = 0, middle = [0, 0], to, aside = 0.8 } = how;
  const turn = (along * Math.PI) / 180;
  const turns = causes
    .toSorted((a, b) => a.at - b.at)
    .map((one) => {
      if (!one.gravity) throw new Error(`"${one.id}" does not turn gravity`);
      const [east, north, up] = one.gravity.down;
      if (Math.abs(east * Math.sin(turn) + north * Math.cos(turn)) > 0.01)
        throw new Error(`"${one.id}" pulls along the passage, and people can only be turned across it`);
      const right = east * Math.cos(turn) - north * Math.sin(turn);
      return { at: one.at, over: one.gravity.over ?? 0, degrees: (Math.atan2(-right, -up) * 180) / Math.PI };
    });
  const degrees = (time: number): number => {
    let now = 0;
    for (const one of turns) {
      if (time <= one.at) break;
      const way = ((one.degrees - now + 540) % 360) - 180;
      if (Math.abs(way) > 175)
        throw new Error("turn gravity upside down in two steps, so that it is clear which way it goes");
      now += way * (one.over > 0 ? soft(time, one.at, one.at + one.over) : 1);
    }
    return now;
  };
  const from = Math.max(0, (turns[0]?.at ?? 0) - 0.1);
  const step = 1 / 240;
  const leans: number[] = [];
  let [place, speed] = [degrees(from), 0];
  for (let time = from; time <= to + 1; time += step) {
    speed += (UPRIGHT * (degrees(time - NOTICE) - place) - BRAKE * speed) * step;
    place += speed * step;
    leans.push(place);
  }
  const lean = (time: number): number => leans[Math.max(0, Math.round((time - from) / step))] ?? place;
  const high = tall / 2;
  // From the middle line to the ground below them. In the corner, nobody who is a little aside goes through a wall.
  const under = (time: number): number => {
    const angle = (lean(time) * Math.PI) / 180;
    const [up, over] = [Math.max(0.01, Math.abs(Math.cos(angle))), Math.max(0.01, Math.abs(Math.sin(angle)))];
    return Math.min((high - aside * over) / up, (half - aside * up) / over);
  };
  // They stay in the guide: what stands on a thing that the guide leaves out is left out with it, and this carries a wolf as well.
  const tiny: Prop["size"] = [0.01, 0.01, 0.01];
  const name = causes[0]?.id ?? "gravity";
  const movedBy = `gravity, because of "${name}"`;
  const pivot: Prop = {
    id: `${name}-turns`,
    at: middle,
    facing: along,
    lift: round(high),
    size: tiny,
    movedBy,
    moves: keys(from, to, (time) => ({ tilt: [0, lean(time)] }), 1 / 24),
  };
  const floor: Prop = {
    id: `${name}-floor`,
    on: pivot.id,
    at: [0, 0],
    lift: round(-under(from)),
    size: tiny,
    moves: keys(from, to, (time) => ({ lift: -under(time) }), 1 / 24),
  };
  return { floor: floor.id, props: [pivot, floor], degrees, lean };
}
