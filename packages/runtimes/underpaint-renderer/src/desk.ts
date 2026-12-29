/** What `underpaint open` answers and `underpaint desk` writes. All times are seconds of the finished film, and all places are metres. */

import type { Air, Performer, Prop, Triple } from "@underpaint/block-in-stage/scene.ts";

/** What people of the theatre call it. */
export type Craft = "blocking" | "business" | "performance" | "dialogue";

/** Something that somebody does. */
export interface Deed {
  who: string;
  does: string;
  craft: Craft;
  /** The words of a spoken line. */
  line?: string;
  start: number;
  end?: number;
}

/** Something that is heard besides the lines. */
export interface Heard {
  caption?: string;
  /** The place itself, what the story needs, or what the film stops for. */
  level: "bed" | "main" | "peak";
  /** Who or what it comes from. */
  of?: string;
  like: string[];
  file?: string;
  how?: string;
  start: number;
  end: number;
  /** The second at which its caption goes. The sound itself may go on. */
  read: number;
}

/** A stretch of a shot in which somebody or something is in the picture. */
export interface Sight {
  of: string;
  start: number;
  end: number;
}

export interface Shot {
  id: string;
  /** Description from the same camera that draws the guide. */
  rig?: string;
  start: number;
  end: number;
  deeds: Deed[];
  sights: Sight[];
}

/** What happens at a key frame. */
export type Kind =
  | "change"
  | "contact"
  | "event"
  | "place"
  | "opening"
  | "entry"
  | "answer"
  | "line"
  | "act"
  | "arrival";

export interface Key {
  shot: string;
  film: number;
  kind: Kind;
  why: string;
  /** What a picture says here and the guide film cannot. */
  fixes: string;
  /** From 0 to 1. */
  worth: number;
  /** Whether a video model needs a picture of it. The others are for whoever reads the storyboard. */
  paint: boolean;
  people: string[];
}

interface Finding {
  rule: string;
  /** A suggestion says what may look better. Nothing is wrong there. */
  severity: "error" | "warning" | "suggestion";
  who: string;
  /** The clock of the scene, not of the film. */
  at: number;
  message: string;
  fix: string;
}

/** Optional directing notes. Their intervals use the clock of the original performance. */
interface Advice {
  code: string;
  beat: string;
  sceneSeconds: [number, number];
  reason: string;
  try: string;
  tradeoff: string;
}

/** What stands for somebody in the guide film: a box, one solid with a head, or a body with arms and legs. */
export type Likeness = "box" | "blob" | "body";

/** What stands for somebody in one shot, and why. */
export interface Shown {
  who: string;
  shot: string;
  shape: Likeness;
  /** How soft it is all through the shot, from 0 to 1. */
  blur: number;
  /** Whether somebody chose it. The other is Underpaint's choice. */
  shapeByHand: boolean;
  blurByHand: boolean;
  /** From when to when Underpaint makes them soft by itself, on the clock of the scene. */
  soft: [number, number][];
  why: string;
}

/** A choice for the guide film. Nothing in the place of a value gives it back to Underpaint. */
export interface Choice {
  scene: string;
  shot: string;
  who: string;
  reach: "shot" | "scene" | "film";
  set: { shape: Likeness | null } | { blur: number | null };
}

/** How far the look is decided, from 0 to 100, and what is missing, the most useful first. */
interface LookScore {
  score: number;
  shots: { shot: string; score: number; parts: [string, number][] }[];
  gaps: { part: string; worth: number; shots: string[]; at: number; message: string; fix: string }[];
}

export interface Plan {
  id: string;
  /** The person or thing that the shot is about. */
  of: string;
  from: number;
  size: string;
  lens: number;
  angle?: string;
  side?: string;
  operator?: string;
  without?: string[];
  /** The way of a camera that goes from place to place. It has no angle and no side. */
  path?: { time: number; lens?: number }[];
}

/** One scene, with its own clock. */
export interface Desk {
  /** The name of the file that says all this. */
  script: string;
  scene: {
    id: string;
    look?: string;
    picture: [number, number];
    ground?: { material: string; colour?: string };
    light?: { sky?: string };
    props: Prop[];
    cast: Performer[];
    shots: Plan[];
  };
  shots: Shot[];
  keys: Key[];
  sounds: Heard[];
  /** The sounds and the voices of the whole scene in one file. */
  sound?: string | undefined;
  /** Why some lines have no voice. */
  mute?: string;
  /** Their colour in the guide film, and that of their top when the scene names none. */
  people: { id: string; guide: Triple; top: string }[];
  /** The props that somebody uses or wears, or that move. The others dress the set. */
  handled: string[];
  air: Air;
  findings: Finding[];
  advice?: Advice[];
  shown: Shown[];
  look: LookScore;
  prompt: string;
  /** One picture for each key frame, and the same small. */
  stills: string[];
  thumbs: string[];
  takes: { name: string; file: string }[];
  pictures: { of: string; file: string }[];
  /** Everybody and everything drawn alone: a small square for beside a name, and the file with all their sides. */
  portraits: { of: string; face: string; sheet: string }[];
}

/** What a sound is called: its caption, or what it is made of. */
export const heardAs = ({ caption, like, file }: Heard): string =>
  caption ?? (like.length > 0 ? like.join(", ") : file) ?? "sound";

/** "stone-cross" as a reader would write it. */
export const named = (id: string): string => {
  const words = id.replaceAll("-", " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
};

/** "0:08.01" */
export const clock = (time: number): string => `${Math.floor(time / 60)}:${(time % 60).toFixed(2).padStart(5, "0")}`;

/** "0:08", for what is no finer than a second. */
export const short = (time: number): string =>
  `${Math.floor(Math.round(time) / 60)}:${String(Math.round(time) % 60).padStart(2, "0")}`;

/** "2.5 s", or "1:12" from a minute on. */
export const lasting = (time: number): string => (time < 59.95 ? `${Number(time.toFixed(1))} s` : short(time));

export const pictureOf = (desk: Desk, of: string): string | undefined =>
  desk.pictures.find((picture) => picture.of === of)?.file;
