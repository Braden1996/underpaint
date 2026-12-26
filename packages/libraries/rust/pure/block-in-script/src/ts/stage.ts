import type { Material, Prop } from "./schema.ts";

/** A place on the ground, `[east, north]`, in metres. */
export type Place = [number, number];

/** A person or a prop, or its name. Use the thing itself: a wrong name is then an error in the editor. */
export type Named = string | { readonly id: string };

/** Something that stands somewhere: a place, a prop, or an actor. */
export type Spot = Place | Prop | { readonly id: string; readonly place: Place };

/** Metres from the skin of a body to what it stands in front of. */
const CLEAR = 0.45;
/** Metres between two people who hand something over or talk in confidence. */
export const TALKING = 0.85;

export const round = (value: number): number => Math.round(value * 1000) / 1000;

export function nameOf(one: Named): string {
  return typeof one === "string" ? one : one.id;
}

export function placeOf(spot: Spot): Place {
  if (Array.isArray(spot)) return spot;
  return "place" in spot ? spot.place : [spot.at[0], spot.at[1]];
}

/** The bearing from one place to another, clockwise from north. */
export function bearing(from: Spot, to: Spot): number {
  const [a, b] = [placeOf(from), placeOf(to)];
  return round(((Math.atan2(b[0] - a[0], b[1] - a[1]) * 180) / Math.PI + 360) % 360);
}

/** The place at some metres from `from`, on the straight line to `to`. */
export function toward(from: Spot, to: Spot, metres: number): Place {
  const [a, b] = [placeOf(from), placeOf(to)];
  const share = metres / (Math.hypot(b[0] - a[0], b[1] - a[1]) || 1);
  return [round(a[0] + (b[0] - a[0]) * share), round(a[1] + (b[1] - a[1]) * share)];
}

/** Metres from the middle of a prop to its edge, along this bearing. */
function edge(thing: Prop, way: number): number {
  const turn = ((way - (thing.facing ?? 0)) * Math.PI) / 180;
  const [across, along] = [Math.abs(Math.sin(turn)), Math.abs(Math.cos(turn))];
  return Math.min(thing.size[0] / 2 / Math.max(across, 1e-6), thing.size[1] / 2 / Math.max(along, 1e-6));
}

/** Where somebody who comes from `from` stops: in front of a person, clear of a prop, or at a place. */
export function reachable(from: Spot, to: Spot, gap?: number): Place {
  if (Array.isArray(to)) return gap === undefined ? to : toward(to, from, gap);
  if ("place" in to) return toward(to, from, gap ?? TALKING);
  return toward(to, from, edge(to, bearing(to, from)) + (gap ?? CLEAR));
}

/** The four sides of a prop, from the point of view of the prop. Its front points along `facing`. */
export type Beside = "front" | "right" | "back" | "left";

/** A place beside a prop, and the bearing that looks at it: `actor("osric", { ...beside(hearth, "front"), … })`. */
export function beside(thing: Prop, side: Beside = "front", gap: number = CLEAR): { at: Place; facing: number } {
  const way = (thing.facing ?? 0) + { front: 0, right: 90, back: 180, left: 270 }[side];
  const far = edge(thing, way) + gap;
  const turn = (way * Math.PI) / 180;
  const at: Place = [round(thing.at[0] + Math.sin(turn) * far), round(thing.at[1] + Math.cos(turn) * far)];
  return { at, facing: bearing(at, thing) };
}

/** One solid thing. Keep it in a `const`, and pass that around instead of its name. */
export function prop(id: string, how: Omit<Prop, "id">): Prop {
  return { id, ...how };
}

/** A thing that starts in a hand. It needs no place of its own. */
export function held(id: string, how: Omit<Prop, "id" | "at">): Prop {
  return { id, at: [0, 0], ...how };
}

/** A table: a top that people see over, and two legs. The first one is the top, and has the name. */
export function table(id: string, how: Omit<Prop, "id" | "shape" | "lift">): [Prop, Prop, Prop] {
  const { size, look, image, ...rest } = how;
  const [wide, deep, high] = size;
  const thick = 0.07;
  const turn = ((rest.facing ?? 0) * Math.PI) / 180;
  const leg = (name: string, side: number): Prop => {
    const out = side * (wide / 2 - 0.1);
    const at: Place = [round(rest.at[0] + Math.cos(turn) * out), round(rest.at[1] - Math.sin(turn) * out)];
    return { ...rest, id: `${id}-${name}`, at, size: [0.08, round(deep * 0.8), round(high - thick)] };
  };
  const top: Prop = {
    ...rest,
    id,
    size: [wide, deep, thick],
    lift: round(high - thick),
    ...(look && { look }),
    ...(image && { image }),
  };
  return [top, leg("left", -1), leg("right", 1)];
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
  how: Omit<Wall, "gaps" | "look"> & {
    /** How the walls look. A side of its own look is not like the others: `{ east: "Rough stone" }`. */
    look?: string | Partial<Record<"north" | "east" | "south" | "west", string>>;
    ceiling?: boolean;
    gaps?: Partial<Record<"north" | "east" | "south" | "west", Gap[]>>;
  } = {},
): Prop[] {
  const { gaps = {}, ceiling = true, look, ...rest } = how;
  const { height = 2.8, thick = 0.2 } = rest;
  const [x, y] = [wide / 2 + thick / 2, deep / 2 + thick / 2];
  const corner = (east: number, north: number): Place => [round(at[0] + east * x), round(at[1] + north * y)];
  const side = (name: "north" | "east" | "south" | "west", from: Place, to: Place): Prop[] => {
    const words = typeof look === "string" ? look : look?.[name];
    return wall(`${id}-${name}`, from, to, { ...rest, gaps: gaps[name] ?? [], ...(words && { look: words }) });
  };
  const top: Prop = { id: `${id}-ceiling`, at, size: [wide, deep, 0.1], lift: height, material: "wood" };
  return [
    ...side("north", corner(-1, 1), corner(1, 1)),
    ...side("east", corner(1, 1), corner(1, -1)),
    ...side("south", corner(1, -1), corner(-1, -1)),
    ...side("west", corner(-1, -1), corner(-1, 1)),
    ...(ceiling ? [top] : []),
  ];
}
