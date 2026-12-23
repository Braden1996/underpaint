/** What `underpaint open` answers and `underpaint desk` writes. All times are seconds of the finished film, and all places are metres. */

export type Triple = [number, number, number];

export interface Frame {
  /** Eye, the way it looks, its up, and the lens in millimetres. */
  camera: number[];
  /** For each person, eight numbers for each part of the body, the face and the clothes. */
  people: number[][];
  /** For each person the skirt of their coat or robe: the way to their right, and five numbers for each ring. */
  skirts: number[][];
  /**
   * For each prop its middle, and the ways of its width, depth and height. A prop that changes has its size and the
   * share of its glow after them.
   */
  props: number[][];
}

export interface Deed {
  who: string;
  does: string;
  start: number;
  end?: number;
}

export interface Shot {
  id: string;
  start: number;
  end: number;
  deeds: Deed[];
  track: { parts: string[][]; frames: Frame[] };
}

/** What happens at a key frame. */
export type Kind = "change" | "contact" | "opening" | "answer" | "line" | "act" | "arrival";

export interface Key {
  shot: string;
  film: number;
  kind: Kind;
  why: string;
  /** What a picture says here and the guide film cannot. */
  fixes: string;
  /** From 0 to 1. */
  worth: number;
  people: string[];
}

export interface Finding {
  rule: string;
  severity: string;
  who: string;
  /** The clock of the scene, not of the film. */
  at: number;
  message: string;
  fix: string;
}

export interface Prop {
  id: string;
  size: Triple;
  shape?: "block" | "cylinder" | "ball" | "cone" | "ring" | "roof";
  material?: string;
  colour?: string;
  look?: string;
  /** With a reach of 0 it shines and lights nothing. */
  glow?: { colour: string; reach: number };
}

export interface Performer {
  id: string;
  height: number;
  look?: string;
  wears?: { cut?: string; head?: string; top?: string; legs?: string; hair?: string; skin?: string };
}

export interface Plan {
  id: string;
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

/** The light of the scene, as the film has it. Colours are linear. */
export interface Air {
  /** The way to the sun, and its light. */
  sun: Triple;
  beam: Triple;
  /** The sky overhead, and at the horizon. */
  top: Triple;
  low: Triple;
  /** Light on what faces up, and on what faces down. */
  above: Triple;
  below: Triple;
  haze: number;
  exposure: number;
}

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
  /** Their colour in the guide film, and that of their top when the scene names none. */
  people: { id: string; guide: Triple; top: string }[];
  air: Air;
  findings: Finding[];
  prompt: string;
  stills: string[];
  takes: { name: string; file: string }[];
  pictures: { of: string; file: string }[];
}

export const seconds = (desk: Desk): number => desk.shots.at(-1)?.end ?? 0;

export const shotAt = (desk: Desk, time: number): Shot => {
  const found = desk.shots.find((shot) => time < shot.end) ?? desk.shots.at(-1);
  if (!found) throw new Error("this scene has no shots");
  return found;
};

/** The last key frame that has come by, in the shot that is showing. */
export const keyAt = (desk: Desk, time: number): number => {
  const shot = shotAt(desk, time).id;
  const last = desk.keys.findLastIndex((key) => key.shot === shot && key.film <= time + 0.05);
  return last < 0 ? desk.keys.findIndex((key) => key.shot === shot) : last;
};

/** "stone-cross" as a reader would write it. */
export const named = (id: string): string => {
  const words = id.replaceAll("-", " ");
  return words.charAt(0).toUpperCase() + words.slice(1);
};

/** "0:08.01" */
export const clock = (time: number): string => `${Math.floor(time / 60)}:${(time % 60).toFixed(2).padStart(5, "0")}`;

/** The second of the film at a second of the scene. */
export const filmed = (desk: Desk, scene: number): number => {
  const plans = desk.scene.shots.map((plan, index) => ({ from: plan.from, shot: desk.shots[index] }));
  const found = plans.find(({ from, shot }) => shot && scene >= from && scene <= from + shot.end - shot.start);
  return found?.shot ? scene - found.from + found.shot.start : 0;
};

export const css = ([red, green, blue]: Triple): string =>
  `rgb(${[red, green, blue].map((part) => Math.round(part * 255)).join(" ")})`;

export const pictureOf = (desk: Desk, of: string): string | undefined =>
  desk.pictures.find((picture) => picture.of === of)?.file;
