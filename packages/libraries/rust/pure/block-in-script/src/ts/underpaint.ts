import { Actor } from "./actor.ts";
import { group, rig } from "./camera.ts";
import { type CameraPath, way } from "./moving.ts";
import type {
  Beat,
  Blur,
  CameraBase,
  CameraRig,
  Detail,
  Expect,
  Motion,
  Performer,
  Prop,
  Scene,
  Shot,
  Side,
  Sound,
  Stand,
} from "./schema.ts";
import { nameOf, round } from "./stage.ts";
import type { Named } from "./stage.ts";

export { Actor, actor, played, spoken, together } from "./actor.ts";
export * as camera from "./camera.ts";
export type {
  Beat,
  CameraBase,
  CameraCue,
  CameraRig,
  FilmLanguage,
  Motion,
  Movie,
  Performer,
  Preferences,
  Prop,
  Scene,
  Shot,
} from "./schema.ts";
export { asOne, cause, fallTime, tipping } from "./causes.ts";
export type { Passage, Tipping } from "./causes.ts";
export { character, chosen, extras, movie, sequence, set, thing, tried } from "./library.ts";
export type { Kept } from "./library.ts";
export { beast, keys, part, soft, way } from "./moving.ts";
export type { Beast, CameraPath } from "./moving.ts";
export { bearing, beside, held, prop, reachable, room, scenery, table, toward, wall } from "./stage.ts";
export type { Beside, Gap, Named, Place, SetPieces, Spot, Wall } from "./stage.ts";

/** How long a shot lasts: some `seconds`, or `until` a second of the story. */
type Length = { seconds: number; until?: never } | { until: number; seconds?: never };

type Framing = Omit<Shot, "from" | "seconds" | "of" | "over" | "toward" | "without" | "rig" | "move" | "path"> & {
  of: Named;
  over?: Named;
  toward?: Named;
  without?: Named[];
  /** Without it, the shot starts where the last one ends. */
  from?: number;
};

/** A rig owns its trajectory. */
type Legacy = (Pick<Shot, "move" | "path"> & { rig?: never }) | { path: CameraPath; move?: never; rig?: never };
interface Controlled {
  move?: never;
  path?: never;
}
type SubjectRig = Controlled & { rig: CameraRig & { base: Extract<CameraBase, { kind: "subject" }> } };
type Oriented = Controlled & { side?: "front"; over?: never; toward?: never };
type GroupRig = Oriented & { rig: CameraRig & { base: Extract<CameraBase, { kind: "group" }> } };
type Positioned = Oriented & { rig: CameraRig; angle?: "eye level" };
type Shared = Omit<Framing, "of" | "size"> &
  Oriented & {
    of: readonly [Named, Named, ...Named[]];
    size?: "full";
    side?: never;
    rig?: never;
  };

/** One shot. Give a single subject and size or a list of two or more to keep everyone in view.
 * It lasts for some `seconds`, or `until` a second of the story: `until: osric.now`. */
export type Take = Length & (Shared | (Framing & (Legacy | SubjectRig | GroupRig | Positioned)));

type Moment = Omit<Beat, "id" | "subject" | "listener"> & { subject?: Named; listener?: Named };

/**
 * Mark an intention in scene seconds. Cuts at either end leave a hold intact.
 * `beat("news", {from: told, until: reply, subject: nora, purpose: "reaction", rhythm: "hold"})`
 * keeps the pause open to inspection. Choose `fragment` if cutting away is the point.
 * The note in `why` stays with the director. Put hard promises in `expect` or `direction`.
 */
export function beat(id: string, { subject, listener, ...rest }: Moment): Beat {
  return {
    id,
    ...rest,
    ...(subject !== undefined && { subject: nameOf(subject) }),
    ...(listener !== undefined && { listener: nameOf(listener) }),
  };
}

/**
 * Shots one after the other. Use `of: [jo, lee]` to frame both, Jo on the left at mid-shot.
 * The first two subjects set the line. Use angle to look down or up. For timed cues use camera.group.
 * A path of marks takes its times from the cut.
 * Use `path: { eye: [0, -5, 2], at: [0, 0, 1], to: { eye: [0, -3, 1] } }` to move toward a fixed point.
 * For an exact route or a change of lens use way() or a list of timed stands.
 */
export function cut(...takes: Take[]): Shot[] {
  const shots: Shot[] = [];
  let clock = 0;
  for (const { from: start, seconds, until, of, over, toward, without, path, ...rest } of takes) {
    const from = start ?? clock;
    const long = round(seconds ?? until - from);
    clock = round(from + long);
    if (!(Number.isFinite(from) && from >= 0 && Number.isFinite(clock) && clock > from && long > 0)) {
      throw new RangeError(`shot "${rest.id}" needs a nonnegative start and a later end`);
    }
    const marks = path !== undefined && !Array.isArray(path);
    if ((rest.rig !== undefined && path !== undefined) || (marks && rest.move !== undefined)) {
      throw new TypeError(`shot "${rest.id}" must use one of path, rig or move`);
    }
    const shared = isGroup(of);
    if (shared) {
      if (of.length < 2 || new Set(of.map(nameOf)).size !== of.length) {
        throw new RangeError(`shot "${rest.id}" needs at least two distinct subjects`);
      }
      if (
        path ||
        rest.rig ||
        rest.move ||
        over !== undefined ||
        toward !== undefined ||
        rest.side !== undefined ||
        (rest.size !== undefined && rest.size !== "full")
      ) {
        throw new TypeError(`shot "${rest.id}" frames the whole group. Use angle or set a separate camera.group rig`);
      }
    }
    const size = shared ? "full" : rest.size;
    if (size === undefined) throw new TypeError(`shot "${rest.id}" needs a size for its subject`);
    shots.push({
      ...rest,
      size,
      ...(shared && { rig: rig(group([of[1], ...of.slice(2)])) }),
      ...(path !== undefined && { path: marks ? way(from, clock, path) : path }),
      from,
      seconds: long,
      of: nameOf(shared ? of[0] : of),
      ...(over !== undefined && { over: nameOf(over) }),
      ...(toward !== undefined && { toward: nameOf(toward) }),
      ...(without && { without: without.map(nameOf) }),
    });
  }
  return shots;
}

function isGroup(of: Take["of"]): of is Shared["of"] {
  return Array.isArray(of);
}

/** The next whole second. Video models make films of whole seconds: `until: whole(osric.now)`. */
export function whole(time: number): number {
  return Math.ceil(round(time));
}

/** A shot without what `between` works out for it. */
type Rest = Omit<Framing, "of" | "over" | "side" | "toward"> & Length & (Legacy | SubjectRig);

/** Keep the first person as the subject in both(). Check the partner's visibility or use camera.group to fit both. */
interface Dialogue {
  /** Frame the first person from one side, oriented by the line to the other. */
  both: (take: Rest) => Take;
  /** Show who over the other person's shoulder. */
  over: (who: Named, take: Rest) => Take;
  /** Show who from the front, on the same side of the line. */
  single: (who: Named, take: Rest) => Take;
}

/**
 * Two people, filmed from one side of the line between them, so that they never swap places at a
 * cut. The camera stays on the `side` of the first one, as that person sees it when they look at the other. It holds
 * wherever the two happen to look.
 */
export function between(one: Named, other: Named, side: "left" | "right" = "right"): Dialogue {
  const hand = (who: Named): "left" | "right" => {
    if (nameOf(who) === nameOf(one)) return side;
    return side === "left" ? "right" : "left";
  };
  const facing = (who: Named): Side => `front ${hand(who)}`;
  const partner = (who: Named): Named => (nameOf(who) === nameOf(one) ? other : one);
  return {
    /** Both of them, from the side. */
    both: (take: Rest): Take => ({ ...take, of: one, toward: other, side }),
    /** The face of one of them, over the shoulder of the other. */
    over: (who: Named, take: Rest): Take => ({ ...take, of: who, over: partner(who), side: facing(who) }),
    /** One of them, from the front. */
    single: (who: Named, take: Rest): Take => ({ ...take, of: who, toward: partner(who), side: facing(who) }),
  };
}

/**
 * One sound. Take its times from the script, so that it moves along with it:
 * `sound("coins land on the table", { start: osric.now, of: oak, like: ["coins"] })`.
 */
export function sound(caption: string, how: Omit<Sound, "caption" | "of"> & { of?: Named }): Sound {
  const { of, ...rest } = how;
  return { caption, ...rest, ...(of !== undefined && { of: nameOf(of) }) };
}

/**
 * A moment that the guide film shows out of focus, so that the video model works out the detail from `does`. Name the
 * people and props that go soft as one group, or take `"all"` for the whole picture. Layers may overlap:
 * `blur([mara, tom], 4.8, 6.8, "they run along the wall, feet on the wallpaper")`, and
 * `blur("all", 5.3, 5.9, "the corridor turns on its side", { amount: 0.4 })`.
 */
export function blur(
  of: Named | Named[],
  start: number,
  end: number,
  does: string,
  how: Pick<Blur, "amount" | "ease" | "head" | "tall" | "shot"> = {},
): Blur {
  const names = of === "all" ? [] : [of].flat().map(nameOf);
  return { ...(names.length > 0 && { of: names }), start: round(start), end: round(end), does, ...how };
}

/**
 * How much the guide film shows of somebody, where that is not left to Underpaint: the shape, and apart from it the blur.
 * Name people, or take `"all"`, and put it into the `guide` of the scene:
 * `shows([mara, tom], { shape: "box", shot: "leap" })`, and `shows(mara, { shape: "blob", blur: 0, why: "her look tells it" })`.
 */
export function shows(of: Named | Named[], how: Omit<Detail, "of">): Detail {
  const names = of === "all" ? [] : [of].flat().map(nameOf);
  return { ...(names.length > 0 && { of: names }), ...how };
}

/** Use actors or their ids for human gait. For an animal use the trunk returned by `beast()`. */
type MotionOptions = Omit<Motion, "feet" | "stride" | "paws"> & {
  feet?: (Actor | Performer | string)[];
  stride?: (Actor | Performer | string)[];
  paws?: (Prop | string)[];
};

function contacts({ feet, stride, paws, ...rest }: MotionOptions): Motion {
  return {
    ...rest,
    ...(feet && { feet: feet.map(nameOf) }),
    ...(stride && { stride: stride.map(nameOf) }),
    ...(paws && { paws: paws.map(nameOf) }),
  };
}

/** Everything that a scene can hold. Lists may hold lists, so that `...wall(…)` needs no dots. */
export type Script = Omit<Scene, "version" | "fps" | "cast" | "props" | "place" | "motion"> & {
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

/** Place a set once. Offsets on carriers, relative rigs and heights within a guide stay local. */
function elevate(film: Scene, level: number): Scene {
  if (!Number.isFinite(level)) throw new RangeError(`scene "${film.id}" needs a finite level in metres`);
  const up = ([x, y, z]: Stand["eye"]): Stand["eye"] => [x, y, round(level + z)];
  const stand = (key: Stand): Stand => ({ ...key, eye: up(key.eye), at: up(key.at) });
  const shots = film.shots?.map((shot): Shot => {
    const { path, rig: setup } = shot;
    const base = setup?.base;
    if (setup && base?.kind === "fixed") {
      return { ...shot, rig: { ...setup, base: { ...base, eye: up(base.eye), at: up(base.at) } } };
    }
    if (!path) return shot;
    return { ...shot, path: path.map(stand) };
  });
  const cast = film.cast?.map((person) =>
    person.on === undefined ? { ...person, lift: level + (person.lift ?? 0) } : person,
  );
  const props = film.props?.map((prop) => {
    if (prop.on !== undefined) return prop;
    const moves = prop.moves?.map((key) => (key.lift === undefined ? key : { ...key, lift: level + key.lift }));
    return { ...prop, lift: level + (prop.lift ?? 0), ...(moves && { moves }) };
  });
  return { ...film, ...(cast && { cast }), ...(props && { props }), ...(shots && { shots }) };
}

/** The scene, as the file that `underpaint` reads. Set `level` once for a raised stage or bridge. */
export function scene(script: Script): Scene {
  const cast = (script.cast ?? []).map((person) => (person instanceof Actor ? person.script() : person));
  const { place, motion, level, ...rest } = script;
  const set = typeof place === "object" ? place.is : place;
  const result: Scene = {
    version: 1,
    fps: 24,
    ...rest,
    ...(set !== undefined && { place: set }),
    ...(motion && { motion: contacts(motion) }),
    cast,
    props: (script.props ?? []).flat(),
  };
  return level === undefined || level === 0 ? result : elevate(result, level);
}
