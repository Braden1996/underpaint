# Camera controls and recipes

[All topics](README.md)

Each function below is a member of `camera`. For the rig of a take use `camera.rig(base, ...cues)` or one recipe.
See [CameraBase and CameraCue](schema-rig.md) for every option and [Shot](schema-shots.md) for framing and older moves.
`Options` takes the fields of the named cue except `kind`. `BaseOptions` does the same for a base.

```ts
import { camera, cut } from './underpaint.ts';
const shots = cut({
  id: 'sea', of: traveller, seconds: 6, size: 'medium', lens: 35,
  rig: camera.rig(
    camera.subject(),
    camera.orbit({ degrees: 180 }),
    camera.dolly({ distanceRatio: 1.3, span: [0.5, 1] }),
  ),
});
```

The orbit runs for six seconds. The camera begins to pull away halfway through.
For a still view, use `operator: 'locked'` with `rig: camera.rig(camera.subject())`.
For a rider's point of view, try a mount with `anchor: 'eyes'`, `offset: [0, 0.4, 0]` and `aim: [0, 8, 0]`.
Choose a visible subject on the road. Check the horizon and possible obstructions in the animatic.

## camera.rig

One starting view and any number of cues. Each starts on the original shot clock, holds its result and defaults to a smooth move from 0 to 1. Leave out move and path when using a rig. For a half circle use camera.rig(camera.subject(), camera.orbit({ degrees: 180 })).

```text
rig<B extends CameraBase>(base: B, ...cues: CameraCue[]): Rig<B>
```

## camera.span

Convert a story interval into shot fractions. Use camera.span({from: 4, seconds: 6}, news) when the dolly should finish on the actor's cue. Cut the interval explicitly if it spans shots.

```text
span(
  shot: Pick<Shot, "from" | "seconds">,
  interval: Pick<Beat, "from" | "until">,
): NonNullable<CameraCue["span"]>
```

## camera.subject

Frame the shot's subject. Use camera.subject() with size and side, or choose fixed for a known mark.

```text
subject(): Base<"subject">
```

## camera.fixed

Start at two world points in metres. Use camera.fixed({ eye: [0,-5,2], at: [0,0,1] }) for a repeatable view. A moving actor can leave it.

```text
fixed(options: BaseOptions<"fixed">): Base<"fixed">
```

## camera.route

Track around bends. Use camera.route({ offset: [3,0,0] }) for a side view. A fixed view makes speed across the frame clearer.

```text
route(options: BaseOptions<"route">): Base<"route">
```

## camera.mount

Ride with someone. Use camera.mount({ host: rider, anchor: "eyes", offset: [0,0.4,0] }) to look at the shot's subject. Give a local aim to see ahead instead. Use a route if the host should stay in view.

```text
mount(options: Mount): Base<"mount">
```

## camera.group

Fit the subject and other targets. For a simple two-shot use `cut` with `of: [speaker, listener]`. Set the shot's angle to look over or up at them. For timed cues or different margins use `rig: camera.rig(camera.group([listener], { margin: 0.1 }))` with `of: speaker`.

```text
group(
  targets: readonly [Named, ...Named[]],
  options: Omit<BaseOptions<"group">, "targets"> = {},
): Base<"group">
```

## camera.orbit

Rotate clockwise from above. Use camera.orbit({ degrees: -360 }) for a full reverse turn. An arc reveals the far side. Hold still when seeing it would give the game away.

```text
orbit(options: Options<"orbit">): Cue<"orbit">
```

## camera.verticalArc

Elevate around the aim at constant radius. Use camera.verticalArc({ degrees: 100 }) to go over the top. Use pedestal instead to translate on a straight line.

```text
verticalArc(options: Options<"verticalArc">): Cue<"verticalArc">
```

## camera.dolly

Multiply eye distance. Use camera.dolly({ distanceRatio: 0.8 }) to close one fifth of the gap. This changes perspective. Zoom from the same point when the background must stay aligned.

```text
dolly(options: Options<"dolly">): Cue<"dolly">
```

## camera.truck

Slide to camera right in metres. Use camera.truck({ metres: -2, holdAim: true }) to move left and keep looking at the mark. Leave holdAim off to reveal what is beside it.

```text
truck(options: Options<"truck">): Cue<"truck">
```

## camera.pedestal

Move up the picture axis in metres. Use camera.pedestal({ metres: -1 }) for a drop with unchanged orientation. Use holdAim to keep the subject centred, or a vertical arc for constant distance.

```text
pedestal(options: Options<"pedestal">): Cue<"pedestal">
```

## camera.pan

Turn right in place. Use camera.pan({ degrees: 45 }) to follow a glance. A cut can hide the intervening space.

```text
pan(options: Options<"pan">): Cue<"pan">
```

## camera.tilt

Turn up in place. Use camera.tilt({ degrees: -15 }) to look down. Move the eye to see over a foreground object.

```text
tilt(options: Options<"tilt">): Cue<"tilt">
```

## camera.roll

Lean clockwise. Use camera.roll({ degrees: 12 }) to tip the horizon. Hold it level if geography matters more.

```text
roll(options: Options<"roll">): Cue<"roll">
```

## camera.zoom

End on a focal length in mm, on a 36 mm wide sensor. Use camera.zoom({ lens: 85 }) to isolate a detail. A dolly gives stronger depth cues.

```text
zoom(options: Options<"zoom">): Cue<"zoom">
```

## camera.dollyZoom

Scale distance and focal length together. Use camera.dollyZoom({ distanceRatio: 0.7 }) for a changing background. It owns both channels. A simple push lets the face grow instead.

```text
dollyZoom(options: Options<"dollyZoom">): Cue<"dollyZoom">
```

## camera.spiral

Spiral towards the subject or open out, changing elevation along the way. Use `camera.spiral({degrees: 360, rise: 15, distanceRatio: 0.65})` with a high angle for an aerial reveal. Keep the radius constant with a simple orbit if the geography needs to read.

```text
spiral({ degrees, distanceRatio, rise, ...timing }: Sweep & { rise: number }): Framed
```

## camera.backwardOrbit

Widen while going round. Use `camera.backwardOrbit({ degrees: -60, distanceRatio: 1.4 })` to introduce a second figure. Stay on one side if an eyeline must hold.

```text
backwardOrbit({ degrees, distanceRatio, ...timing }: Sweep): Framed
```

## camera.pendulum

Swing round a subject and return. Use `camera.pendulum({degrees: 35})` to glance past something in the foreground. Hold the view instead if the audience needs time to study it.

```text
pendulum({ degrees, span: [start, end] = [0, 1], ...rest }: Options<"orbit">): Framed
```

## camera.risingReveal

Rise along the camera's up axis, looking back at the mark. Use `camera.risingReveal({metres: 3})` to clear a foreground wall. Choose tilt if there is no need to see over it.

```text
risingReveal(options: Omit<Options<"pedestal">, "holdAim">): Framed
```

## camera.slowPush

Nudge the viewer closer. `camera.slowPush()` closes 12% of the distance over the shot. A short span makes it faster. Hold still to let a small gesture carry the change.

```text
slowPush({ distanceRatio = 0.88, ...timing }: Partial<Options<"dolly">> = {}): Framed
```

## camera.whipPan

Snap across intervening space. `camera.whipPan({degrees: 65})` turns during the middle tenth. Use a cut if the intervening action would give away the destination.

```text
whipPan({ span: during = [0.45, 0.55], ...options }: Options<"pan">): Framed
```

## camera.overheadFlight

Fly across a world mark, looking straight down. Use `camera.overheadFlight({at: [0,0,0], height: 12, metres: 5})`. Height is above the mark. The target moves across the frame. Use group when faces must stay in view.

```text
overheadFlight({ at, height, metres, ...timing }: Flight): Rig<Base<"fixed">>
```

## camera.delayedTracking

Chase the action a little late. `camera.delayedTracking({offset: [2,-4,1]})` lags by 0.3 s. Use a plain route when movement and camera must start together.

```text
delayedTracking({ delay = 0.3, ...options }: BaseOptions<"route">): Rig<Base<"route">>
```

## camera.fpvBank

Bank partway through a flight and level out. Use `camera.fpvBank(view, { degrees: -20 })` with a mount, route or fixed base. Leave the horizon level when the audience needs its bearings.

```text
fpvBank<B extends Extract<CameraBase, { kind: "route" | "mount" | "fixed" }>>(
  view: B,
  { degrees, span: [start, end] = [0, 1], ...rest }: Options<"roll">,
): Rig<B>
```

## Base (local type)

```text
type Base<K extends CameraBase["kind"]> = Extract<CameraBase, { kind: K }>;
```

## BaseOptions (local type)

```text
type BaseOptions<K extends CameraBase["kind"]> = Omit<Base<K>, "kind">;
```

## Cue (local type)

```text
type Cue<K extends CameraCue["kind"]> = Extract<CameraCue, { kind: K }>;
```

## Options (local type)

```text
type Options<K extends CameraCue["kind"]> = Omit<Cue<K>, "kind">;
```

## Rig (local type)

```text
type Rig<B extends CameraBase> = Omit<CameraRig, "base" | "clock"> & { base: B };
```

## Timing (local type)

```text
type Timing = Pick<CameraCue, "span" | "ease">;
```

## Mount (local type)

```text
type Mount = Omit<BaseOptions<"mount">, "host"> & { host: Named };
```

## Framed (local type)

```text
type Framed = Rig<Base<"subject">>;
```

## Sweep (local type)

```text
type Sweep = Options<"orbit"> & Pick<Options<"dolly">, "distanceRatio">;
```

## Flight (local type)

```text
type Flight = Pick<Base<"fixed">, "at"> & Timing & { height: number; metres: number };
```
