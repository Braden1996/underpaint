# Places, props and rooms

[All topics](README.md)

Use `[east, north]` for a place. Pass actors and [props](schema-stage.md) directly to helpers. A plain string is checked only when Underpaint loads the scene. Wall thickness defaults to 0.2 metres, height to 2.8 metres and `beside()` leaves a gap of 0.45 metres. Here `Spot` describes a place. The [cast schema](schema-cast.md) uses that name for a point on a body.

## Place

A place on the ground, `[east, north]`, in metres.

```text
type Place = [number, number];
```

## Named

A person or a prop, or its name. Use the thing itself: a wrong name is then an error in the editor.

```text
type Named = string | { readonly id: string };
```

## Spot

Something that stands somewhere: a place, a prop, or an actor.

```text
type Spot = Place | Prop | { readonly id: string; readonly place: Place };
```

## bearing

The bearing from one place to another, clockwise from north.

```text
bearing(from: Spot, to: Spot): number
```

## toward

The place at some metres from `from`, on the straight line to `to`.

```text
toward(from: Spot, to: Spot, metres: number): Place
```

## reachable

Where somebody who comes from `from` stops: in front of a person, clear of a prop, or at a place.

```text
reachable(from: Spot, to: Spot, gap?: number): Place
```

## Beside

The four sides of a prop, from the point of view of the prop. Its front points along `facing`.

```text
type Beside = "front" | "right" | "back" | "left";
```

## beside

A place beside a prop, and the bearing that looks at it: `actor("osric", { ...beside(hearth, "front"), … })`.

```text
beside(thing: Prop, side: Beside = "front", gap: number = CLEAR): { at: Place; facing: number }
```

## prop

One solid thing. Keep it in a `const`, and pass that around instead of its name.

```text
prop(id: string, how: Omit<Prop, "id">): Prop
```

## held

A prop that starts in a hand. Use a hold action or actor.hold() to carry it. After release it drops unless given a body or a path. For a throw or flight, give only the subsequent positions in moves. Underpaint starts the path at the actual hand.

```text
held(id: string, how: Omit<Prop, "id" | "at">): Prop
```

## table

A table: a top that people see over, and two legs. The first one is the top, and has the name.

```text
table(id: string, how: Omit<Prop, "id" | "shape" | "lift">): [Prop, Prop, Prop]
```

## Gap

An opening in a wall. With a `door`, a door with that name fills it.

```text
interface Gap {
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
```

## SetPieces

Set pieces in one material. All return ordinary props, measured from the stage.

```text
interface SetPieces {
  /** One prop with the shared finish. */
  block: (id: string, how: Omit<Prop, "id">) => Prop;
  /** Two equal pieces named `id--1` and `id-1`, flanking a gap centred at `at`. Give the size of one piece. */
  pair: (id: string, how: Structure & { gap: number }) => [Prop, Prop];
  /** A centred opening in a wall of the given overall size. Measure top and sill from the stage. */
  gate: (id: string, how: Structure & { opening: Required<Pick<Gap, "width" | "top">> & Pick<Gap, "sill"> }) => Prop[];
  /** One floor named `id`, or a row of slabs named `id-0`, `id-1` and so on from the first edge. */
  floor: (id: string, how: FloorOptions) => Prop[];
}
```

## scenery

Reuse a finish across a set. A deck can be one floor or many independently movable slabs. `const stone = scenery({ material: "stone" })` `stone.floor("path", { from: [0, -8], to: [0, 0], width: 2, thick: 0.3, count: 4 })`

```text
scenery(finish: Pick<Prop, "material" | "colour"> = {}): SetPieces
```

## Wall

What a wall is made of.

```text
type Wall = { height?: number; thick?: number; material?: Material; gaps?: Gap[] } & Pick<
  Prop,
  "colour" | "look"
>;
```

## wall

A straight wall from one place to another, in as many pieces as its openings need.

```text
wall(id: string, from: Place, to: Place, how: Wall = {}): Prop[]
```

## room

Four walls round a middle, named `<id>-north` and so on, and a ceiling.

```text
room(
  id: string,
  at: Place,
  [wide, deep]: [number, number],
  how: Omit<Wall, "gaps" | "look"> & {
    /** How the walls look. A side of its own look is not like the others: `{ east: "Rough stone" }`. */
    look?: string | Partial<Record<"north" | "east" | "south" | "west", string>>;
    ceiling?: boolean;
    gaps?: Partial<Record<"north" | "east" | "south" | "west", Gap[]>>;
  } = {},
): Prop[]
```

## TALKING (stage.ts only)

Metres between two people who hand something over or talk in confidence.

```text
const TALKING = 0.85;
```

## round (stage.ts only)

Round times and positions to three decimal places.

```text
const round = (value: number): number => Math.round(value * 1000) / 1000;
```

## nameOf (stage.ts only)

Resolve a string or a reference to its id.

```text
nameOf(one: Named): string
```

## placeOf (stage.ts only)

Resolve a ground position, an actor's latest mark or a prop's initial place.

```text
placeOf(spot: Spot): Place
```

## Structure (local type)

```text
type Structure = Pick<Prop, "at" | "size" | "lift" | "facing" | "look">;
```

## FloorOptions (local type)

A level floor between the middles of two opposite edges.

```text
interface FloorOptions {
  from: Place;
  to: Place;
  width: number;
  thick: number;
  /** Height of the walking surface. Defaults to the stage level. */
  top?: number;
  /** Number of equal slabs along the run. Without it, one solid floor. */
  count?: number;
  /** Clearance between slabs. Half a gap is left at each end. */
  gap?: number;
  look?: Prop["look"];
}
```
