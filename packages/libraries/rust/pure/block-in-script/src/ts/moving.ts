import type { CameraEase, Form, Key, Material, Prop, Stand } from "./schema.ts";
import { nameOf, round } from "./stage.ts";
import type { Named, Place } from "./stage.ts";

/** Seconds between two keys of something that is worked out from a function. */
const STEP = 1 / 12;

const wave = (turns: number): number => Math.sin(turns * 2 * Math.PI);

/** From 0 to 1 between two seconds, with a soft start and stop: `soft(t, 2, 3.5)`. */
export function soft(time: number, from: number, to: number): number {
  const share = Math.min(1, Math.max(0, (time - from) / (to - from)));
  return share * share * (3 - 2 * share);
}

/** Degrees that a leg swings to each side at so many steps in a second. */
const swing = (steps: number): number => Math.min(1, steps / 1.4) * (steps >= 1.8 ? 42 : 24);

/** Degrees that a wing beats, `late` for its outer half. */
const beat = (time: number, late: number): number => 28 * wave(time * 1.3 - late);

/** How wide, how long and how high something is, written as short as a scene needs it. */
const sized = (wide: number, long: number, high: number): Prop["size"] => [round(wide), round(long), round(high)];

/** The seconds of the keys, with one before and one after, so that nothing rests at the first or the last picture. */
function clock(from: number, to: number, step: number): number[] {
  const count = Math.ceil((to - from) / step) + 1;
  return Array.from({ length: count + 2 }, (_, index) => from + (index - 1) * step);
}

/** Every number in it, written as short as a scene needs it. Nothing else changes, so what comes out has the type of what went in. */
function even<What>(value: What): What;
function even(value: unknown): unknown {
  if (typeof value === "number") return round(value);
  if (Array.isArray(value)) return value.map((one: unknown) => even(one));
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(Object.entries(value).map(([name, inner]) => [name, even(inner)]));
}

/** Keys from a function of the time: `moves: keys(0, 8, (t) => ({ lift: 2 + Math.sin(t) }))`. */
export function keys(from: number, to: number, pose: (time: number) => Omit<Key, "time">, step: number = STEP): Key[] {
  return clock(from, to, step).map((time: number): Key => even({ time, ...pose(time) }));
}

type Point = Readonly<Stand["eye"]>;

/** Where a shot starts and what changes by its end. Each point is [east, north, up] in metres. */
export interface CameraPath {
  /** Where the camera starts. */
  eye: Point;
  /** The point in the centre of the first picture. */
  at: Point;
  /** Move the camera, change its aim, or both. Omit to hold the starting composition. */
  to?: { eye: Point; at?: Point } | { eye?: Point; at: Point };
  /** Smooth by default, easing from 0.3 s before the cut to 0.3 s past the end. Choose linear to keep pace with a runner. */
  ease?: CameraEase;
}

function point(value: unknown): value is Point {
  return (
    Array.isArray(value) &&
    value.length === 3 &&
    Number.isFinite(value[0]) &&
    Number.isFinite(value[1]) &&
    Number.isFinite(value[2])
  );
}

function along(a: Point, b: Point = a): (share: number) => Stand["eye"] {
  if (!point(a) || !point(b)) throw new TypeError("Camera marks need three finite coordinates [east, north, up].");
  return (k) => [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
}

function follow(from: number, to: number, { eye, at, to: end, ease = "smooth" }: CameraPath) {
  if (ease !== "smooth" && ease !== "linear") throw new TypeError("Choose smooth or linear for path.ease.");
  if (end !== undefined && end?.eye === undefined && end?.at === undefined) {
    throw new TypeError("Give path.to an eye or at point.");
  }
  const look = along(eye, end?.eye);
  const aim = along(at, end?.at);
  return (time: number) => {
    // Ease past both cuts so the camera is already travelling on the first frame.
    const k = ease === "linear" ? (time - from) / (to - from) : soft(time, from - 0.3, to + 0.3);
    return { eye: look(k), at: aim(k) };
  };
}

/** A camera that goes the way of a function: `path: way(0, 6, (t) => ({ eye: [0, 8 * t, 1], at: [0, 8 * t + 5, 1] }))`. */
export function way(
  from: number,
  to: number,
  stand: CameraPath | ((time: number) => Omit<Stand, "time">),
  step: number = typeof stand === "function" ? STEP : 1 / 6,
): Stand[] {
  if (!(Number.isFinite(from) && Number.isFinite(to) && from < to && Number.isFinite(step) && step > 0)) {
    throw new RangeError("A camera path needs an increasing interval and a positive step in seconds.");
  }
  const pose = typeof stand === "function" ? stand : follow(from, to, stand);
  return clock(from, to, step).map((time: number): Stand => even({ time, ...pose(time) }));
}

/** Something that sticks to a prop or a person: `part(goblin, "ear-left", { spot: "head", at: [-0.1, 0], … })`. */
export function part(on: Named, id: string, how: Omit<Prop, "id" | "on">): Prop {
  return { id: `${nameOf(on)}-${id}`, on: nameOf(on), ...how };
}

/** How an animal is built and how it moves. All sizes are metres. */
export interface Beast {
  /** Where it goes. The bearing and the tilt are those of its back. */
  way: (time: number) => { at: Place; facing?: number; lift?: number; tilt?: [number, number] };
  from: number;
  to: number;
  /** From the ground to its back: a wolf that carries an orc is 1.3. */
  tall: number;
  /** From the chest to the tail. Without it, a little more than it is tall. */
  long?: number;
  /** Steps in each second. 0 stands, 1 walks, and 2 or more gallops. */
  steps?: number | ((time: number) => number);
  colour: string;
  /** The colour of the mane and the tail. */
  mane?: string;
  /** How far the head is held above the back, as a share of its height: 0.1 for a wolf, 0.5 for a horse. */
  neck?: number;
  /** The length of the muzzle, as a share of the head. */
  muzzle?: number;
  /** The breadth of each wing. Without it, there are none. */
  wings?: number;
  /** The colour of the wings. */
  skin?: string;
  look?: string;
  /** How it moves, in words for the video model. Without it, from its steps and its wings. */
  does?: string;
}

/** What an animal does at its fastest, in words. */
function gait({ from, to, steps = 2, wings, does }: Beast): string {
  if (does !== undefined) return does;
  const most = typeof steps === "number" ? steps : Math.max(...clock(from, to, 0.25).map(steps));
  if (most === 0)
    return wings !== undefined && wings !== 0
      ? "beats its wings with slow, heavy strokes, and its body sinks and rises"
      : "stands and breathes";
  if (most < 1.4) return "walks with loose, heavy steps";
  return most < 1.8 ? "trots" : "gallops with its whole weight, all four feet off the ground at each bound";
}

/** What stands for an animal in the plain guide: a body without legs, a head that shows its front, and one flat still form for the wings. */
function solids({ tall, neck = 0.1, wings, steps }: Beast, [wide, long, deep]: Prop["size"]): Form[] {
  const flies = wings !== undefined && steps === 0;
  // An animal that flies ends at its belly. One that walks stands on the ground, as people do in the guide.
  const [low, high] = flies ? [0, deep] : [deep - tall, tall];
  const body: Form = {
    at: [0, 0],
    lift: round(low),
    size: sized(wide * 1.15, long * 1.25, high),
    shape: "ball",
  };
  const front: Form = {
    at: [0, round(long * 0.52)],
    lift: round(deep * 0.12 + tall * neck),
    size: sized(wide * 0.62, tall * 0.42, wide * 0.7),
    shape: "ball",
  };
  const flat: Form[] =
    wings !== undefined && wings !== 0
      ? [
          {
            at: [0, round(long * 0.05)],
            lift: round(deep * 0.75),
            size: sized(wings * 2, long * 0.55, 0.06),
          },
        ]
      : [];
  return [body, front, ...flat];
}

/**
 * An animal on four legs, with or without wings, as one thing with many parts. The first prop is its trunk and has the
 * name, so shots and looks use that name. The plain guide shows one solid in its place. A rider has `on: <name>` and rides `saddle`.
 */
export function beast(id: string, how: Beast): { props: Prop[]; saddle: Prop; trunk: Prop } {
  const { tall, colour, from, to } = how;
  const long = how.long ?? tall * 1.15;
  const [deep, wide] = [tall * 0.42, tall * 0.36];
  const leg = tall - deep;
  const cloth: { material: Material; colour: string } = { material: "cloth", colour };
  const pace = how.steps ?? 2;
  const steps = typeof pace === "number" ? () => pace : pace;
  // The legs have to know how many steps were made, and not only how fast they are now.
  const made = (time: number): number => {
    if (typeof pace === "number") return (time - from) * pace;
    let all = 0;
    for (let at = from; at < time; at += STEP) all += steps(at) * Math.min(STEP, time - at);
    return all;
  };
  const bob = (time: number): number => Math.min(1, steps(time) / 2) * 0.05 * tall * wave(made(time));
  const trunk: Prop = {
    id,
    at: how.way(from).at,
    size: [wide, long, deep],
    shape: "ball",
    ...cloth,
    ...(how.look !== undefined && { look: how.look }),
    does: gait(how),
    movedBy: "its own legs",
    guide: solids(how, [wide, long, deep]),
    moves: keys(from, to, (time) => {
      const { at, facing = 0, lift = 0, tilt = [0, 0] } = how.way(time);
      const rock = Math.min(1, steps(time) / 2) * 6 * wave(made(time) + 0.25);
      return { at, facing, lift: lift + leg + bob(time), tilt: [tilt[0] + rock, tilt[1]] };
    }),
  };
  const on = (name: string, more: Omit<Prop, "id" | "on" | "material">): Prop => part(id, name, { ...cloth, ...more });
  const saddle = part(id, "saddle", { at: [0, 0], lift: deep * 0.62, size: [wide * 0.8, long * 0.3, deep * 0.4] });
  const legs = [-1, 1].flatMap((side) =>
    [-1, 1].flatMap((end) => {
      const name = `${end > 0 ? "front" : "back"}-${side > 0 ? "right" : "left"}`;
      // In a gallop both front legs go nearly together. In a walk the legs cross.
      const phase = (time: number) => {
        const cross = side * end > 0 ? 0 : 0.5;
        const together = (end > 0 ? 0 : 0.45) + (side > 0 ? 0 : 0.12);
        return made(time) + (steps(time) >= 1.8 ? together : cross);
      };
      const upper = on(`leg-${name}`, {
        at: [round(side * wide * 0.3), round(end * long * 0.33)],
        lift: round(deep * 0.45),
        size: sized(tall * 0.13, tall * 0.17, leg * 0.62),
        shape: "cylinder",
        tilt: [180, 0],
        colour,
        moves: keys(from, to, (time) => ({ tilt: [180 + swing(steps(time)) * wave(phase(time)), 0] })),
      });
      const lower = part(upper, "shin", {
        ...cloth,
        at: [0, 0],
        lift: round(leg * 0.58),
        size: sized(tall * 0.08, tall * 0.09, leg * 0.66),
        shape: "cylinder",
        moves: keys(from, to, (time) => ({
          tilt: [end * -14 - swing(steps(time)) * 0.8 * Math.max(0, wave(phase(time) + 0.2)), 0],
        })),
      });
      return [upper, lower];
    }),
  );
  const raise = how.neck ?? 0.1;
  const muzzle = how.muzzle ?? 1;
  const head = on("head", {
    at: [0, round(long * 0.5 + tall * (0.2 - raise * 0.12))],
    lift: round(deep * 0.55 + tall * raise),
    size: sized(tall * 0.22, tall * 0.3, tall * 0.26),
    shape: "ball",
    colour,
  });
  const reach = Math.hypot(tall * 0.24, tall * raise + deep * 0.3);
  const face = [
    head,
    on("neck", {
      at: [0, round(long * 0.32)],
      lift: round(deep * 0.45),
      size: sized(tall * 0.15, tall * 0.2, reach + tall * 0.12),
      shape: "cylinder",
      tilt: [round((Math.atan2(long * 0.18 + tall * 0.2, tall * raise + deep * 0.25) * 180) / Math.PI), 0],
      colour: how.mane ?? colour,
    }),
    part(head, "muzzle", {
      ...cloth,
      at: [0, round(tall * 0.1)],
      lift: round(tall * 0.1),
      size: sized(tall * 0.11, tall * 0.11, tall * 0.24 * muzzle),
      shape: "cylinder",
      tilt: [105, 0],
    }),
    ...[-1, 1].map((side) =>
      part(head, side > 0 ? "ear-right" : "ear-left", {
        ...cloth,
        at: [round(side * tall * 0.07), 0],
        lift: round(tall * 0.2),
        size: sized(tall * 0.06, tall * 0.04, tall * 0.13),
        shape: "cone",
      }),
    ),
  ];
  const tail = on("tail", {
    at: [0, round(-long * 0.46)],
    lift: round(deep * 0.65),
    size: sized(tall * 0.1, tall * 0.1, tall * 0.55),
    shape: "cone",
    colour: how.mane ?? colour,
    moves: keys(from, to, (time) => ({ tilt: [-115 + 10 * wave(made(time) + 0.1), 0] })),
  });
  const wings = (how.wings ?? 0) !== 0 ? [-1, 1].flatMap((side) => wing(trunk, side, how.wings ?? 0, how)) : [];
  return { props: [trunk, saddle, ...legs, ...face, tail, ...wings], saddle, trunk };
}

/** One wing: an arm that beats, and a hand that follows it late. */
function wing(trunk: Prop, side: number, breadth: number, how: Beast): Prop[] {
  const [, long, deep] = trunk.size;
  const name = side > 0 ? "right" : "left";
  const skin: { material: Material; colour: string } = { material: "cloth", colour: how.skin ?? how.colour };
  const arm = part(trunk, `wing-${name}`, {
    ...skin,
    at: [round(side * trunk.size[0] * 0.3), round(long * 0.12)],
    lift: round(deep * 0.75),
    size: sized(0.05, long * 0.62, breadth * 0.5),
    moves: keys(how.from, how.to, (time) => ({ tilt: [0, side * (78 - beat(time, 0))] })),
  });
  const hand = part(arm, "tip", {
    ...skin,
    at: [0, round(-long * 0.08)],
    lift: round(breadth * 0.49),
    size: sized(0.04, long * 0.44, breadth * 0.55),
    moves: keys(how.from, how.to, (time) => ({ tilt: [-14, side * (14 - 1.1 * beat(time, 0.18))] })),
  });
  return [arm, hand];
}
