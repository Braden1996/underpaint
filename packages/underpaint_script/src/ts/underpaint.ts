import type { Action, Expect, Floor, Hand, Light, Material, Pace, Performer, Prop, Scene, Shot } from "./schema.ts";

/** A place on the ground, `[east, north]`, in metres. */
export type Place = [number, number];

/** A name, a kind of action, and everything about it that the script does not work out. */
type Of<Kind extends Action["kind"], Known extends string> = Omit<Extract<Action, { kind: Kind }>, "kind" | Known>;

const round = (value: number): number => Math.round(value * 1000) / 1000;

/** The bearing from one place to another, clockwise from north. */
export function bearing(from: Place, to: Place): number {
  return round(((Math.atan2(to[0] - from[0], to[1] - from[1]) * 180) / Math.PI + 360) % 360);
}

/** The place at some metres from `from`, on the straight line to `to`. */
export function toward(from: Place, to: Place, metres: number): Place {
  const far = Math.hypot(to[0] - from[0], to[1] - from[1]) || 1;
  const share = metres / far;
  return [round(from[0] + (to[0] - from[0]) * share), round(from[1] + (to[1] - from[1]) * share)];
}

/** Metres in one second. Each is the middle of what the check allows. */
const SPEED: Record<Pace, number> = { stroll: 0.8, walk: 1.35, run: 3.4 };

/**
 * One person, whose script is written in order. Each thing starts when the last one ends, and takes as long as it
 * takes: a walk by its length, a line by its words. `now` is where the script has got to.
 */
export class Actor {
  readonly id: string;
  now = 0;
  place: Place;
  readonly #person: Performer;
  readonly #actions: Action[] = [];

  constructor(id: string, person: Omit<Performer, "id" | "actions">) {
    this.id = id;
    this.place = person.at;
    this.#person = { id, ...person };
  }

  /** Goes on at this second, for example when somebody else has finished: `osric.at(wren.now)`. */
  at(time: number): this {
    this.now = round(time);
    return this;
  }

  wait(seconds: number): this {
    return this.at(this.now + seconds);
  }

  /** Goes in straight lines through these places. */
  walk(...to: Place[]): this {
    return this.go("walk", ...to);
  }

  go(pace: Pace, ...to: Place[]): this {
    for (const place of to) {
      const far = Math.hypot(place[0] - this.place[0], place[1] - this.place[1]);
      const start = this.now;
      this.wait(Math.max(0.4, far / SPEED[pace]));
      this.#actions.push({ kind: "walk", to: place, pace, start, end: this.now });
      this.place = place;
    }
    return this;
  }

  /** Looks at somebody or something from now on. It takes no time, so the next thing starts at once. */
  look(at: string): this {
    return this.#add({ kind: "look", at, start: this.now }, 0);
  }

  turn(to: number): this {
    return this.#add({ kind: "turn", to, start: this.now }, 0.6);
  }

  /** Says a line. Without `seconds`, it takes as long as its words. */
  say(line: string, seconds: number = 0.4 + line.trim().split(/\s+/).length / 2.7): this {
    return this.#add({ kind: "say", line, start: this.now, end: round(this.now + seconds) }, seconds);
  }

  /** Holds a prop from now on, until `end`. It takes no time. */
  hold(prop: string, how: Partial<Of<"hold", "prop" | "start">> = {}): this {
    return this.#add({ kind: "hold", prop, hand: "right", start: this.now, end: 9999, ...how }, 0);
  }

  /** Lets go of a prop, which falls. */
  drop(prop: string): this {
    const held = this.#actions.findLast((action) => action.kind === "hold" && action.prop === prop);
    if (held?.kind !== "hold") throw new Error(`${this.id} does not hold "${prop}"`);
    held.end = this.now;
    return this;
  }

  /** Hands a prop over. The hands meet 0.7 seconds from now. */
  give(prop: string, to: string | Actor, hand: Hand = "right"): this {
    const start = round(this.now + 0.7);
    return this.#add({ kind: "give", prop, to: typeof to === "string" ? to : to.id, hand, start }, 1.3);
  }

  /** Puts a hand on somebody or something for some seconds. */
  reach(at: string, seconds = 1, how: Partial<Of<"reach", "at" | "start" | "end">> = {}): this {
    const start = round(this.now + 0.6);
    return this.#add({ kind: "reach", at, hand: "right", start, end: round(start + seconds), ...how }, seconds + 1.2);
  }

  /** Hits somebody or something. It lands 0.6 seconds from now, and `now` is then that moment. */
  strike(at: string, how: Partial<Of<"strike", "at" | "start">> = {}): this {
    const start = round(this.now + 0.6);
    return this.#add({ kind: "strike", at, hand: "right", start, ...how }, 0.6);
  }

  open(prop: string, how: Partial<Of<"open", "prop" | "start" | "end">> = {}): this {
    const start = round(this.now + 0.6);
    const end = round(start + 1.2);
    return this.#add({ kind: "open", prop, hand: "right", hinge: "left", degrees: 85, start, end, ...how }, 1.8);
  }

  /** Takes a pose for some seconds. It takes one more to stand up again. */
  pose(pose: Of<"pose", never>["pose"], seconds: number, on?: string): this {
    const end = round(this.now + seconds);
    return this.#add({ kind: "pose", pose, ...(on && { on }), start: this.now, end }, seconds + 1);
  }

  /** What the scene file holds. */
  script(): Performer {
    return { ...this.#person, actions: this.#actions };
  }

  #add(action: Action, seconds: number): this {
    this.#actions.push(action);
    return this.wait(seconds);
  }
}

/** A person whose script is written in order. */
export function actor(id: string, person: Omit<Performer, "id" | "actions">): Actor {
  return new Actor(id, person);
}

/** An opening in a wall. With a `door`, a door with that name fills it. */
export interface Gap {
  /** Metres from where the wall starts to the middle of the opening. */
  at: number;
  /** Without it: 1. */
  width?: number;
  /** The top and the bottom of the opening. Without them: 2.1 and 0. */
  top?: number;
  sill?: number;
  door?: string;
  /** More about the door. */
  look?: Partial<Omit<Prop, "id" | "at" | "size" | "facing">>;
}

/** What a wall is made of. */
export type Wall = { height?: number; thick?: number; material?: Material; gaps?: Gap[] } & Pick<
  Prop,
  "colour" | "look"
>;

/** A straight wall from one place to another, in as many pieces as its openings need. */
export function wall(id: string, from: Place, to: Place, how: Wall = {}): Prop[] {
  const { height = 2.8, thick = 0.2, material = "plaster", gaps = [], ...rest } = how;
  const long = Math.hypot(to[0] - from[0], to[1] - from[1]);
  const facing = round((bearing(from, to) + 270) % 360);
  const props: Prop[] = [];
  const piece = (name: string, start: number, end: number, low: number, high: number): void => {
    if (end - start < 0.01 || high - low < 0.01) return;
    const size: Prop["size"] = [round(end - start), thick, round(high - low)];
    props.push({ ...rest, id: name, at: toward(from, to, (start + end) / 2), size, facing, lift: low, material });
  };
  let done = 0;
  gaps
    .toSorted((a, b) => a.at - b.at)
    .forEach(({ at, width = 1, top = 2.1, sill = 0, door, look }, index) => {
      const [start, end] = [at - width / 2, at + width / 2];
      if (start < done || end > long) throw new Error(`opening ${index + 1} of "${id}" does not fit in the wall`);
      piece(`${id}-${index + 1}`, done, start, 0, height);
      piece(`${id}-over-${index + 1}`, start, end, top, height);
      piece(`${id}-under-${index + 1}`, start, end, 0, sill);
      if (door) {
        const size: Prop["size"] = [width, Math.min(thick, 0.08), round(top - sill)];
        props.push({ material: "wood", ...look, id: door, at: toward(from, to, at), size, facing, lift: sill });
      }
      done = end;
    });
  piece(gaps.length > 0 ? `${id}-${gaps.length + 1}` : id, done, long, 0, height);
  return props;
}

/** Four walls round a middle, named `<id>-north` and so on, and a ceiling. */
export function room(
  id: string,
  at: Place,
  [wide, deep]: [number, number],
  how: Omit<Wall, "gaps"> & {
    ceiling?: boolean;
    gaps?: Partial<Record<"north" | "east" | "south" | "west", Gap[]>>;
  } = {},
): Prop[] {
  const { gaps = {}, ceiling = true, ...rest } = how;
  const { height = 2.8, thick = 0.2 } = rest;
  const [x, y] = [wide / 2 + thick / 2, deep / 2 + thick / 2];
  const corner = (east: number, north: number): Place => [round(at[0] + east * x), round(at[1] + north * y)];
  const side = (name: "north" | "east" | "south" | "west", from: Place, to: Place): Prop[] =>
    wall(`${id}-${name}`, from, to, { ...rest, gaps: gaps[name] ?? [] });
  const top: Prop = { id: `${id}-ceiling`, at, size: [wide, deep, 0.1], lift: height, material: "wood" };
  return [
    ...side("north", corner(-1, 1), corner(1, 1)),
    ...side("east", corner(1, 1), corner(1, -1)),
    ...side("south", corner(1, -1), corner(-1, -1)),
    ...side("west", corner(-1, -1), corner(-1, 1)),
    ...(ceiling ? [top] : []),
  ];
}

/** Shots one after the other. `from` follows from the shot before, unless it is given. */
export function cut(...shots: (Omit<Shot, "from"> & { from?: number })[]): Shot[] {
  let clock = 0;
  return shots.map((shot) => {
    const from = shot.from ?? clock;
    clock = round(from + shot.seconds);
    return Object.assign(shot, { from });
  });
}

/** Everything that a scene can hold. Lists may hold lists, so that `...wall(…)` needs no dots. */
export type Script = Omit<Scene, "version" | "fps" | "cast" | "props"> & {
  fps?: number;
  cast?: (Performer | Actor)[];
  props?: (Prop | Prop[])[];
  light?: Light;
  ground?: Floor;
  expect?: Expect[];
};

/** The scene, as the file that `underpaint` reads. */
export function scene(script: Script): Scene {
  const cast = (script.cast ?? []).map((person) => (person instanceof Actor ? person.script() : person));
  return { version: 1, fps: 24, ...script, cast, props: (script.props ?? []).flat() };
}
