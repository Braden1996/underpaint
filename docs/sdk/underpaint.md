# Scenes, beats and cuts

[All topics](README.md)

Build a [scene](schema.md) with `scene()`. Pass your [shots](schema-shots.md) to `cut(...takes)`.
A take can use `seconds` or `until`. A [beat](schema-language.md) describes part of the performance, even across cuts.
A shot decides how to film it. For two people, `between()` returns the three choices in Dialogue.

```ts
const news = beat('news', { from: told, until: reply, subject: nora, rhythm: 'hold' });
const talk = between(nora, porter);
const filmLanguage = { beats: [news] };
const shots = cut(
  talk.both({ id: 'arrives', until: told, size: 'wide', lens: 35 }),
  talk.over(nora, { id: 'waits', until: reply, size: 'medium close', lens: 75 }),
);
```

Pass both `filmLanguage` and `shots` to `scene()`. Use the actors' clocks for `told` and `reply`.

## Take

One shot. Give a single subject and size or a list of two or more to keep everyone in view. It lasts for some `seconds`, or `until` a second of the story: `until: osric.now`.

```text
type Take = Length & (Shared | (Framing & (Legacy | SubjectRig | GroupRig | Positioned)));
```

## beat

Mark an intention in scene seconds. Cuts at either end leave a hold intact. `beat("news", {from: told, until: reply, subject: nora, purpose: "reaction", rhythm: "hold"})` keeps the pause open to inspection. Choose `fragment` if cutting away is the point. The note in `why` stays with the director. Put hard promises in `expect` or `direction`.

```text
beat(id: string, { subject, listener, ...rest }: Moment): Beat
```

## cut

Shots one after the other. Use `of: [jo, lee]` to frame both, Jo on the left at mid-shot. The first two subjects set the line. Use angle to look down or up. For timed cues use camera.group. A path of marks takes its times from the cut. Use `path: { eye: [0, -5, 2], at: [0, 0, 1], to: { eye: [0, -3, 1] } }` to move toward a fixed point. For an exact route or a change of lens use way() or a list of timed stands.

```text
cut(...takes: Take[]): Shot[]
```

## whole

The next whole second. Video models make films of whole seconds: `until: whole(osric.now)`.

```text
whole(time: number): number
```

## between

Two people, filmed from one side of the line between them, so that they never swap places at a cut. The camera stays on the `side` of the first one, as that person sees it when they look at the other. It holds wherever the two happen to look.

```text
between(one: Named, other: Named, side: "left" | "right" = "right"): Dialogue
```

## sound

One sound. Take its times from the script, so that it moves along with it: `sound("coins land on the table", { start: osric.now, of: oak, like: ["coins"] })`.

```text
sound(caption: string, how: Omit<Sound, "caption" | "of"> & { of?: Named }): Sound
```

## blur

A moment that the guide film shows out of focus, so that the video model works out the detail from `does`. Name the people and props that go soft as one group, or take `"all"` for the whole picture. Layers may overlap: `blur([mara, tom], 4.8, 6.8, "they run along the wall, feet on the wallpaper")`, and `blur("all", 5.3, 5.9, "the corridor turns on its side", { amount: 0.4 })`.

```text
blur(
  of: Named | Named[],
  start: number,
  end: number,
  does: string,
  how: Pick<Blur, "amount" | "ease" | "head" | "tall" | "shot"> = {},
): Blur
```

## shows

How much the guide film shows of somebody, where that is not left to Underpaint: the shape, and apart from it the blur. Name people, or take `"all"`, and put it into the `guide` of the scene: `shows([mara, tom], { shape: "box", shot: "leap" })`, and `shows(mara, { shape: "blob", blur: 0, why: "her look tells it" })`.

```text
shows(of: Named | Named[], how: Omit<Detail, "of">): Detail
```

## Script

Everything that a scene can hold. Lists may hold lists, so that `...wall(…)` needs no dots.

```text
type Script = Omit<Scene, "version" | "fps" | "cast" | "props" | "place" | "motion"> & {
  fps?: number;
  /** Metres from world ground to the stage. Measure people, props and camera marks from here.
   * A child on a carrier stays in its local coordinates. Supply the visible floor or bridge. */
  level?: number;
  /** A set of the library: `place: shop.as("night")`. */
  place?: string | { readonly is: string };
  cast?: (Performer | Actor)[];
  props?: (Prop | Prop[])[];
  expect?: Expect[];
  /** Physical corrections such as `{ stride: [jo], feet: [jo], paws: [hound.trunk] }`. Camera preferences live in `filmLanguage.motion`. */
  motion?: MotionOptions;
};
```

## scene

The scene, as the file that `underpaint` reads. Set `level` once for a raised stage or bridge.

```text
scene(script: Script): Scene
```

## Length (local type)

How long a shot lasts: some `seconds`, or `until` a second of the story.

```text
type Length = { seconds: number; until?: never } | { until: number; seconds?: never };
```

## Framing (local type)

```text
type Framing = Omit<Shot, "from" | "seconds" | "of" | "over" | "toward" | "without" | "rig" | "move" | "path"> & {
  of: Named;
  over?: Named;
  toward?: Named;
  without?: Named[];
  /** Without it, the shot starts where the last one ends. */
  from?: number;
};
```

## Legacy (local type)

A rig owns its trajectory.

```text
type Legacy = (Pick<Shot, "move" | "path"> & { rig?: never }) | { path: CameraPath; move?: never; rig?: never };
```

## Controlled (local type)

```text
interface Controlled {
  move?: never;
  path?: never;
}
```

## SubjectRig (local type)

```text
type SubjectRig = Controlled & { rig: CameraRig & { base: Extract<CameraBase, { kind: "subject" }> } };
```

## Oriented (local type)

```text
type Oriented = Controlled & { side?: "front"; over?: never; toward?: never };
```

## GroupRig (local type)

```text
type GroupRig = Oriented & { rig: CameraRig & { base: Extract<CameraBase, { kind: "group" }> } };
```

## Positioned (local type)

```text
type Positioned = Oriented & { rig: CameraRig; angle?: "eye level" };
```

## Shared (local type)

```text
type Shared = Omit<Framing, "of" | "size"> &
  Oriented & {
    of: readonly [Named, Named, ...Named[]];
    size?: "full";
    side?: never;
    rig?: never;
  };
```

## Moment (local type)

```text
type Moment = Omit<Beat, "id" | "subject" | "listener"> & { subject?: Named; listener?: Named };
```

## Rest (local type)

A shot without what `between` works out for it.

```text
type Rest = Omit<Framing, "of" | "over" | "side" | "toward"> & Length & (Legacy | SubjectRig);
```

## Dialogue (local type)

Keep the first person as the subject in both(). Check the partner's visibility or use camera.group to fit both.

```text
interface Dialogue {
  /** Frame the first person from one side, oriented by the line to the other. */
  both: (take: Rest) => Take;
  /** Show who over the other person's shoulder. */
  over: (who: Named, take: Rest) => Take;
  /** Show who from the front, on the same side of the line. */
  single: (who: Named, take: Rest) => Take;
}
```

## MotionOptions (local type)

Use actors or their ids for human gait. For an animal use the trunk returned by `beast()`.

```text
type MotionOptions = Omit<Motion, "feet" | "stride" | "paws"> & {
  feet?: (Actor | Performer | string)[];
  stride?: (Actor | Performer | string)[];
  paws?: (Prop | string)[];
};
```
