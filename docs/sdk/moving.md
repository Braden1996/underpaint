# Movement and animals

[All topics](README.md)

Keys and camera paths use the scene clock. The default STEP is 1/12 second. Supply a positive step. The callback also runs just outside the requested interval to preserve motion at the ends.

To stage a runner alongside a hound, keep the actor `jo`, the result of `beast()` and the [ball release](causes.md). Pass their references to `scene()`. The [raw Motion fields](schema-scene.md) use ids in JSON.

```ts
const lands = drop.at + fallTime(1.25);
const race = scene({
  id: 'race', cast: [jo], props: [hound.props, ball], causes: [drop], shots,
  motion: { feet: [jo], stride: [jo], paws: [hound.trunk], protect: [[lands - 0.2, lands + 0.2]] },
});
```

`feet` steadies planted feet. `stride` coordinates running, including torso and arms. Every `protect` pair contains a nonnegative start and a later end in scene seconds. All runners using `stride` retain the recorded gait across those contacts.
`paws` fits the four legs of a complete beast. Use its trunk id. The jointed guide shows the legs. Set `hands: true` for small reachable grip corrections across the cast. An invalid id, wrong target kind or malformed interval gives `invalid-motion`.

Measure first with `underpaint motion scene.ts baseline --check-only --guide jointed`. Omit `--check-only` to try local repairs. Use `underpaint optimize scene.ts comparison --preview` to consider performance and cameras together. Choose a new folder each time. Check the candidate with the intended guide before adopting changes.

## soft

From 0 to 1 between two seconds, with a soft start and stop: `soft(t, 2, 3.5)`.

```text
soft(time: number, from: number, to: number): number
```

## keys

Keys from a function of the time: `moves: keys(0, 8, (t) => ({ lift: 2 + Math.sin(t) }))`.

```text
keys(from: number, to: number, pose: (time: number) => Omit<Key, "time">, step: number = STEP): Key[]
```

## CameraPath

Where a shot starts and what changes by its end. Each point is [east, north, up] in metres.

```text
interface CameraPath {
  /** Where the camera starts. */
  eye: Point;
  /** The point in the centre of the first picture. */
  at: Point;
  /** Move the camera, change its aim, or both. Omit to hold the starting composition. */
  to?: { eye: Point; at?: Point } | { eye?: Point; at: Point };
  /** Smooth by default, easing from 0.3 s before the cut to 0.3 s past the end. Choose linear to keep pace with a runner. */
  ease?: CameraEase;
}
```

## way

A camera that goes the way of a function: `path: way(0, 6, (t) => ({ eye: [0, 8 * t, 1], at: [0, 8 * t + 5, 1] }))`.

```text
way(
  from: number,
  to: number,
  stand: CameraPath | ((time: number) => Omit<Stand, "time">),
  step: number = typeof stand === "function" ? STEP : 1 / 6,
): Stand[]
```

## part

Something that sticks to a prop or a person: `part(goblin, "ear-left", { spot: "head", at: [-0.1, 0], … })`.

```text
part(on: Named, id: string, how: Omit<Prop, "id" | "on">): Prop
```

## Beast

How an animal is built and how it moves. All sizes are metres.

```text
interface Beast {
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
```

## beast

An animal on four legs, with or without wings, as one thing with many parts. The first prop is its trunk and has the name, so shots and looks use that name. The plain guide shows one solid in its place. A rider has `on: <name>` and rides `saddle`.

```text
beast(id: string, how: Beast): { props: Prop[]; saddle: Prop; trunk: Prop }
```

## Point (local type)

```text
type Point = Readonly<Stand["eye"]>;
```
