# Causes and physical events

[All topics](README.md)

Keep an event in a variable. Time a reaction from it with `actor.reacts(event)`. The About type on this page belongs to `cause()`.

For a ball dropped from rest, set `const drop = cause('drop', { at: 1, does: 'A ball drops.' })`. Give the [prop](schema-stage.md) `lift: 1.25` and `body: { until: drop.id, weight: 0.3 }`. Include the ball in `props` and the release in `causes`.
Let physics supply its trajectory. To animate a self-propelled prop use `moves` with `movedBy` instead. Estimate a free fall with `fallTime` and inspect the simulation with `underpaint impacts scene.ts --json`. See [movement and contacts](moving.md) for the runner and hound.

## cause

One thing that happens. Keep it in a `const`, and take the seconds of everything that follows from it: `const kick = cause("kick", { at: blue.now, by: blue, of: wedge, push: [2, 1, 0.5], does: "Blue kicks the wedge out", answers: [red] })`, then `prop("slab", { …, body: { until: kick.id, joint: { kind: "rail", along: [0, 0, 1] } } })` and `red.reacts(kick).dive(gap)`.

```text
cause(id: string, about: About): Cause
```

## fallTime

Seconds that something needs to fall this far: a stone door with 2.4 metres to go needs 0.7.

```text
fallTime(metres: number, pull = 1): number
```

## asOne

Several props as one thing with one weight: `asOne(top, legs, { weight: 30 })`. The first one has the name and the body, and the others stick to it, without the bodies they had. What only stands on it, a vase or a lamp, stays a thing of its own with a body of its own.

```text
asOne(whole: Prop, parts: Prop[], body: Partial<Body> = {}): Prop[]
```

## Passage

A passage in which gravity turns.

```text
interface Passage {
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
```

## Tipping

What turns with gravity, and when.

```text
interface Tipping {
  /** `on: turn.floor` for everybody in the passage. Their `at` is then right of its `middle`, and ahead. */
  floor: string;
  /** Put them into the `props` of the scene. */
  props: Prop[];
  /** Degrees that gravity has turned: what a camera needs that keeps the ground at the bottom of its picture, `roll: -turn.degrees(t)`. */
  degrees: (time: number) => number;
  /** Degrees that people have turned: 0.15 seconds late, a little too far, and back. */
  lean: (time: number) => number;
}
```

## tipping

The floor for people in a passage where gravity turns: `const turn = tipping([tips, rights], { half: 2.3, tall: 3.8, to: 10 })`. Things with a `body` need none of this: they fall by themselves. People have legs, and notice it late.

```text
tipping(causes: Cause[], how: Passage): Tipping
```

## When (local type)

```text
type When =
  | { at: number; later?: never }
  /** So many seconds after the cause in `after`. */
  | { later: number; after: Cause; at?: never };
```

## About (local type)

```text
type About = When &
  Omit<Cause, "id" | "at" | "after" | "by" | "of" | "answers"> & {
    after?: Cause;
    by?: Named;
    of?: Named;
    /** Everybody who notices it. The check then wants to see each of them do something, and not before it. */
    answers?: Named[];
  };
```
