// Printed from the schema. Do not change this file: run `underpaint init` again after an update.
import type * as cast from "./schema-cast.ts";
import type * as language from "./schema-language.ts";
import type * as look from "./schema-look.ts";
import type * as movie from "./schema-movie.ts";
import type * as rig from "./schema-rig.ts";
import type * as scene from "./schema-scene.ts";
import type * as shots from "./schema-shots.ts";
import type * as sound from "./schema-sound.ts";
import type * as stage from "./schema-stage.ts";
export type Action = cast.Action;
export type Grip = cast.Grip;
export type Hand = cast.Hand;
export type Manner = cast.Manner;
export type Pace = cast.Pace;
export type Performer = cast.Performer;
export type Pose = cast.Pose;
export type Spot = cast.Spot;
export type Stunt = cast.Stunt;
export type Attention = language.Attention;
export type Beat = language.Beat;
export type Blend = language.Blend;
export type CameraMotion = language.CameraMotion;
export type FilmLanguage = language.FilmLanguage;
export type Genre = language.Genre;
export type Preferences = language.Preferences;
export type Profile = language.Profile;
export type Purpose = language.Purpose;
export type Rhythm = language.Rhythm;
export type Variation = language.Variation;
export type Viewpoint = language.Viewpoint;
export type Build = look.Build;
export type Colour = look.Colour;
export type Cut = look.Cut;
export type Floor = look.Floor;
export type Front = look.Front;
export type Glow = look.Glow;
export type Head = look.Head;
export type Light = look.Light;
export type Material = look.Material;
export type Outfit = look.Outfit;
export type Scenery = look.Scenery;
export type Sky = look.Sky;
export type Wears = look.Wears;
export type Entry = movie.Entry;
export type Kind = movie.Kind;
export type Made = movie.Made;
export type Own = movie.Own;
export type Placed = movie.Placed;
export type Reference = movie.Reference;
export type Sequence = movie.Sequence;
export type Setting = movie.Setting;
export type Shows = movie.Shows;
export type Style = movie.Style;
export type Version = movie.Version;
export type CameraAnchor = rig.CameraAnchor;
export type CameraBase = rig.CameraBase;
export type CameraCue = rig.CameraCue;
export type CameraEase = rig.CameraEase;
export type CameraHorizon = rig.CameraHorizon;
export type CameraRig = rig.CameraRig;
export type Blur = scene.Blur;
export type Detail = scene.Detail;
export type Direction = scene.Direction;
export type Expect = scene.Expect;
export type Likeness = scene.Likeness;
export type Motion = scene.Motion;
export type Way = scene.Way;
export type Angle = shots.Angle;
export type Event = shots.Event;
export type Move = shots.Move;
export type Operator = shots.Operator;
export type Shot = shots.Shot;
export type Side = shots.Side;
export type Size = shots.Size;
export type Stand = shots.Stand;
export type Level = sound.Level;
export type Noise = sound.Noise;
export type Reader = sound.Reader;
export type Sound = sound.Sound;
export type Voice = sound.Voice;
export type Body = stage.Body;
export type Cause = stage.Cause;
export type Form = stage.Form;
export type Joint = stage.Joint;
export type Key = stage.Key;
export type Prop = stage.Prop;
export type Pull = stage.Pull;
export type Shape = stage.Shape;

/** One scene: a stage, the people on it, and the shots that film them. */
export interface Scene {
  /** The scene format, always 1 for now. */
  version: number;
  /** A short name in kebab-case, used for file names. */
  id: string;
  /** Frames in each second of the finished film. */
  fps: number;
  /** Where the guide film goes soft. Ordinary moments need none. */
  blurs?: Blur[];
  /** The people, and what each one does. Without it: `[]`. */
  cast?: Performer[];
  /** What makes things happen: gravity turns, a wedge is kicked out. A scene that has any is held to it: each thing that moves then needs a `body`, or a `movedBy` that says what moves it. */
  causes?: Cause[];
  /** Physical and performance commitments for a directed scene. */
  direction?: Direction[];
  /** What must be true when the scene is filmed. `check` proves each one. */
  expect?: Expect[];
  /** Optional directing preferences. Dialogue and silent reactions can invite suggestions without a beat. */
  filmLanguage?: FilmLanguage;
  /** Without it: `{"material":"earth"}`. */
  ground?: Floor;
  /** How much the guide film shows of whom, where that is not left to Underpaint. */
  guide?: Detail[];
  /** A finished picture of the place and the light, as a path from the scene file. */
  image?: string;
  /** Without it: `{"haze":0.0,"sky":"day"}`. */
  light?: Light;
  /** How the finished film looks: the place, the light and the style. For the video model. */
  look?: string;
  /** Optional contact corrections measured by the motion rehearsal. */
  motion?: Motion;
  /** The width and height of the film in pixels. Both are even. Without it: `[1280,536]`. */
  picture?: [number, number];
  /** The set of the movie's library that the scene plays in, and its version: "shop" or "shop/night". */
  place?: string;
  /** Walls, doors, tables and everything else that does not act. Without it: `[]`. */
  props?: Prop[];
  /** The places that the scene goes through without a cut, from the first on. `look` then says only what is true of all. */
  scenery?: Scenery[];
  /** The shots in the order they are cut together. Without it: `[]`. */
  shots?: Shot[];
  /** A finished picture of the sky, when `image` does not show it. */
  sky?: string;
  /** What is heard besides the spoken lines. */
  sounds?: Sound[];
}

/** A movie: what `movie.ts` or `movie.json` holds, beside the scenes. Everything in it may be left out. */
export interface Movie {
  /** Optional directing preferences for all the scenes, before local choices. */
  filmLanguage?: Preferences;
  /** How much the guide film shows of whom, in every scene. What a scene says itself goes before what is as close here. */
  guide?: Detail[];
  /** Everybody and everything that the movie shows. Each is described and pictured once. */
  library?: Entry[];
  /** Scenes that belong to no sequence. They stand after the sequences. Without this and without sequences, every scene of the folder is in the movie, in the order of the file names. */
  scenes?: Placed[];
  /** Scenes that share a place and a time, in the order of the movie. */
  sequences?: Sequence[];
  /** How the whole movie is made and photographed. */
  style?: Style;
  title?: string;
}
