import type { Beat, CameraBase, CameraCue, CameraRig, Shot } from "./schema.ts";
import { nameOf } from "./stage.ts";
import type { Named } from "./stage.ts";

type Base<K extends CameraBase["kind"]> = Extract<CameraBase, { kind: K }>;
type BaseOptions<K extends CameraBase["kind"]> = Omit<Base<K>, "kind">;
type Cue<K extends CameraCue["kind"]> = Extract<CameraCue, { kind: K }>;
type Options<K extends CameraCue["kind"]> = Omit<Cue<K>, "kind">;
type Rig<B extends CameraBase> = Omit<CameraRig, "base" | "clock"> & { base: B };
type Timing = Pick<CameraCue, "span" | "ease">;

/**
 * One starting view and any number of cues. Each starts on the original shot clock, holds its result
 * and defaults to a smooth move from 0 to 1. Leave out move and path when using a rig.
 * For a half circle use camera.rig(camera.subject(), camera.orbit({ degrees: 180 })).
 */
export function rig<B extends CameraBase>(base: B, ...cues: CameraCue[]): Rig<B> {
  return cues.length === 0 ? { base } : { base, cues };
}

/**
 * Convert a story interval into shot fractions. Use camera.span({from: 4, seconds: 6}, news)
 * when the dolly should finish on the actor's cue. Cut the interval explicitly if it spans shots.
 */
export function span(
  shot: Pick<Shot, "from" | "seconds">,
  interval: Pick<Beat, "from" | "until">,
): NonNullable<CameraCue["span"]> {
  const start = (interval.from - shot.from) / shot.seconds;
  const end = (interval.until - shot.from) / shot.seconds;
  const slack = Number.EPSILON * 8 * Math.max(1, Math.abs(shot.from), Math.abs(interval.until));
  if (
    !(
      Number.isFinite(end) &&
      shot.seconds > 0 &&
      start >= 0 &&
      start < 1 &&
      start < end &&
      interval.until <= shot.from + shot.seconds + slack
    )
  ) {
    throw new RangeError("put the whole interval inside one positive-length shot, in increasing scene seconds");
  }
  return [start, Math.min(end, 1)];
}

/** Frame the shot's subject. Use camera.subject() with size and side, or choose fixed for a known mark. */
export function subject(): Base<"subject"> {
  return { kind: "subject" };
}

/** Start at two world points in metres. Use camera.fixed({ eye: [0,-5,2], at: [0,0,1] }) for a repeatable view. A moving actor can leave it. */
export function fixed(options: BaseOptions<"fixed">): Base<"fixed"> {
  return { ...options, kind: "fixed" };
}

/** Track around bends. Use camera.route({ offset: [3,0,0] }) for a side view. A fixed view makes speed across the frame clearer. */
export function route(options: BaseOptions<"route">): Base<"route"> {
  return { ...options, kind: "route" };
}

type Mount = Omit<BaseOptions<"mount">, "host"> & { host: Named };

/** Ride with someone. Use camera.mount({ host: rider, anchor: "eyes", offset: [0,0.4,0] }) to look at the shot's subject.
 * Give a local aim to see ahead instead. Use a route if the host should stay in view.
 */
export function mount(options: Mount): Base<"mount"> {
  return { ...options, kind: "mount", host: nameOf(options.host) };
}

/** Fit the subject and other targets. For a simple two-shot use `cut` with `of: [speaker, listener]`.
 * Set the shot's angle to look over or up at them. For timed cues or different margins use
 * `rig: camera.rig(camera.group([listener], { margin: 0.1 }))` with `of: speaker`.
 */
export function group(
  targets: readonly [Named, ...Named[]],
  options: Omit<BaseOptions<"group">, "targets"> = {},
): Base<"group"> {
  return { ...options, kind: "group", targets: targets.map(nameOf) };
}

/** Rotate clockwise from above. Use camera.orbit({ degrees: -360 }) for a full reverse turn.
 * An arc reveals the far side. Hold still when seeing it would give the game away.
 */
export function orbit(options: Options<"orbit">): Cue<"orbit"> {
  return { ...options, kind: "orbit" };
}

/** Elevate around the aim at constant radius. Use camera.verticalArc({ degrees: 100 }) to go over the top.
 * Use pedestal instead to translate on a straight line.
 */
export function verticalArc(options: Options<"verticalArc">): Cue<"verticalArc"> {
  return { ...options, kind: "verticalArc" };
}

/** Multiply eye distance. Use camera.dolly({ distanceRatio: 0.8 }) to close one fifth of the gap.
 * This changes perspective. Zoom from the same point when the background must stay aligned.
 */
export function dolly(options: Options<"dolly">): Cue<"dolly"> {
  return { ...options, kind: "dolly" };
}

/** Slide to camera right in metres. Use camera.truck({ metres: -2, holdAim: true }) to move left and keep looking at the mark.
 * Leave holdAim off to reveal what is beside it.
 */
export function truck(options: Options<"truck">): Cue<"truck"> {
  return { ...options, kind: "truck" };
}

/** Move up the picture axis in metres. Use camera.pedestal({ metres: -1 }) for a drop with unchanged orientation.
 * Use holdAim to keep the subject centred, or a vertical arc for constant distance.
 */
export function pedestal(options: Options<"pedestal">): Cue<"pedestal"> {
  return { ...options, kind: "pedestal" };
}

/** Turn right in place. Use camera.pan({ degrees: 45 }) to follow a glance. A cut can hide the intervening space. */
export function pan(options: Options<"pan">): Cue<"pan"> {
  return { ...options, kind: "pan" };
}

/** Turn up in place. Use camera.tilt({ degrees: -15 }) to look down. Move the eye to see over a foreground object. */
export function tilt(options: Options<"tilt">): Cue<"tilt"> {
  return { ...options, kind: "tilt" };
}

/** Lean clockwise. Use camera.roll({ degrees: 12 }) to tip the horizon. Hold it level if geography matters more. */
export function roll(options: Options<"roll">): Cue<"roll"> {
  return { ...options, kind: "roll" };
}

/** End on a focal length in mm, on a 36 mm wide sensor. Use camera.zoom({ lens: 85 }) to isolate a detail.
 * A dolly gives stronger depth cues.
 */
export function zoom(options: Options<"zoom">): Cue<"zoom"> {
  return { ...options, kind: "zoom" };
}

/** Scale distance and focal length together. Use camera.dollyZoom({ distanceRatio: 0.7 }) for a changing background.
 * It owns both channels. A simple push lets the face grow instead.
 */
export function dollyZoom(options: Options<"dollyZoom">): Cue<"dollyZoom"> {
  return { ...options, kind: "dollyZoom" };
}

type Framed = Rig<Base<"subject">>;
type Sweep = Options<"orbit"> & Pick<Options<"dolly">, "distanceRatio">;

/**
 * Spiral towards the subject or open out, changing elevation along the way. Use
 * `camera.spiral({degrees: 360, rise: 15, distanceRatio: 0.65})` with a high angle for an aerial reveal.
 * Keep the radius constant with a simple orbit if the geography needs to read.
 */
export function spiral({ degrees, distanceRatio, rise, ...timing }: Sweep & { rise: number }): Framed {
  return rig(
    subject(),
    orbit({ degrees, ...timing }),
    dolly({ distanceRatio, ...timing }),
    verticalArc({ degrees: rise, ...timing }),
  );
}

/**
 * Widen while going round. Use `camera.backwardOrbit({ degrees: -60, distanceRatio: 1.4 })`
 * to introduce a second figure. Stay on one side if an eyeline must hold.
 */
export function backwardOrbit({ degrees, distanceRatio, ...timing }: Sweep): Framed {
  if (distanceRatio <= 1) throw new RangeError("use a distanceRatio above one for a backward orbit");
  return rig(subject(), orbit({ degrees, ...timing }), dolly({ distanceRatio, ...timing }));
}

/**
 * Swing round a subject and return. Use `camera.pendulum({degrees: 35})` to glance past something
 * in the foreground. Hold the view instead if the audience needs time to study it.
 */
export function pendulum({ degrees, span: [start, end] = [0, 1], ...rest }: Options<"orbit">): Framed {
  const middle = (start + end) / 2;
  return rig(
    subject(),
    orbit({ degrees, span: [start, middle], ...rest }),
    orbit({ degrees: -degrees, span: [middle, end], ...rest }),
  );
}

/**
 * Rise along the camera's up axis, looking back at the mark. Use `camera.risingReveal({metres: 3})`
 * to clear a foreground wall. Choose tilt if there is no need to see over it.
 */
export function risingReveal(options: Omit<Options<"pedestal">, "holdAim">): Framed {
  return rig(subject(), pedestal({ ...options, holdAim: true }));
}

/**
 * Nudge the viewer closer. `camera.slowPush()` closes 12% of the distance over the shot.
 * A short span makes it faster. Hold still to let a small gesture carry the change.
 */
export function slowPush({ distanceRatio = 0.88, ...timing }: Partial<Options<"dolly">> = {}): Framed {
  if (distanceRatio >= 1) throw new RangeError("use a distanceRatio below one for a push");
  return rig(subject(), dolly({ distanceRatio, ...timing }));
}

/**
 * Snap across intervening space. `camera.whipPan({degrees: 65})` turns during the middle tenth.
 * Use a cut if the intervening action would give away the destination.
 */
export function whipPan({ span: during = [0.45, 0.55], ...options }: Options<"pan">): Framed {
  return rig(subject(), pan({ ...options, span: during }));
}

type Flight = Pick<Base<"fixed">, "at"> & Timing & { height: number; metres: number };

/**
 * Fly across a world mark, looking straight down. Use
 * `camera.overheadFlight({at: [0,0,0], height: 12, metres: 5})`. Height is above the mark.
 * The target moves across the frame. Use group when faces must stay in view.
 */
export function overheadFlight({ at, height, metres, ...timing }: Flight): Rig<Base<"fixed">> {
  if (height <= 0) throw new RangeError("set a positive height above the mark");
  const [east, north, up] = at;
  return rig(fixed({ eye: [east, north, up + height], at }), truck({ metres, ...timing }));
}

/**
 * Chase the action a little late. `camera.delayedTracking({offset: [2,-4,1]})` lags by 0.3 s.
 * Use a plain route when movement and camera must start together.
 */
export function delayedTracking({ delay = 0.3, ...options }: BaseOptions<"route">): Rig<Base<"route">> {
  return rig(route({ delay, ...options }));
}

/**
 * Bank partway through a flight and level out. Use `camera.fpvBank(view, { degrees: -20 })`
 * with a mount, route or fixed base. Leave the horizon level when the audience needs its bearings.
 */
export function fpvBank<B extends Extract<CameraBase, { kind: "route" | "mount" | "fixed" }>>(
  view: B,
  { degrees, span: [start, end] = [0, 1], ...rest }: Options<"roll">,
): Rig<B> {
  const middle = (start + end) / 2;
  return rig(
    view,
    roll({ degrees, span: [start, middle], ...rest }),
    roll({ degrees: -degrees, span: [middle, end], ...rest }),
  );
}
