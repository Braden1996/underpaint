/** What the stage needs of a scene. `underpaint open` answers more, and every place in it is in metres. */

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
  /**
   * For each person the block of room that takes their place in the guide film: how much of it, the height of its front,
   * how soft its edges are, its middle, its size, and its three ways. Nothing for who is as they are.
   */
  loose?: number[][];
  /** How soft each of the scene's `blurs` is, from 0 to 1, and then each prop with a `body`. */
  soft?: number[];
}

/** Where everybody and everything is during one shot. */
export interface Track {
  /** The names of the parts of each body. */
  parts: string[][];
  frames: Frame[];
}

export interface Prop {
  id: string;
  size: Triple;
  shape?: "block" | "cylinder" | "ball" | "cone" | "ring" | "roof";
  material?: string;
  colour?: string;
  look?: string;
  /** What it belongs to: a person who wears it, or a thing that it is a part of. */
  on?: string;
  /** It has a weight of its own, and is soft while it falls. */
  body?: object;
  /** With a reach of 0 it shines and lights nothing. */
  glow?: { colour: string; reach: number };
  /** What stands for it, and for all that is on it, in the guide film. */
  guide?: Form[];
}

/** A plain form of the guide film, measured from the middle of the base of its prop. */
export interface Form {
  at: [number, number];
  lift: number;
  size: Triple;
  shape: NonNullable<Prop["shape"]>;
  /** Degrees that its top leans: forward, and to its right. */
  tilt?: [number, number];
  /** Without it, it is grey. */
  colour?: string;
}

export interface Performer {
  id: string;
  height: number;
  look?: string;
  build?: { head?: number; wide?: number };
  wears?: { cut?: string; head?: string; top?: string; legs?: string; hair?: string; skin?: string };
}

/** How much the guide film shows of somebody: an upright box, a solid with a head, or a body with arms and legs. */
export type Likeness = "box" | "blob" | "body";

/** What was chosen for one person in one shot. */
export interface Detail {
  of?: string[];
  shot?: string;
  shape?: Likeness;
  blur?: number;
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

/** What a shot shows, as the stage sees it. */
export interface Take {
  id: string;
  start: number;
  end: number;
  /** Whom and what the picture shows. */
  sights: { of: string }[];
}

/** A scene that can stand on the stage. */
export interface Staged {
  /** The name of the file that says all this. */
  script: string;
  scene: {
    picture: [number, number];
    ground?: { material: string; colour?: string };
    props: Prop[];
    cast: Performer[];
    /** The shape of whoever is no plain solid, shot by shot. */
    guide?: Detail[];
    /** What goes soft in the guide film. Without names it is the whole picture. */
    blurs?: { of?: string[] }[];
    shots: { id: string; of: string; without?: string[] }[];
  };
  shots: Take[];
  /** Their colour in the guide film, and that of their top when the scene names none. */
  people: { id: string; guide: Triple; top: string }[];
  air: Air;
}

/** The film for people, who need to see everything, or the one for a video model, with a solid for each person. */
export type Dress = "animatic" | "guide";

/** With commas, because three knows no colour without them, and draws it white. */
export const css = ([red, green, blue]: Triple): string =>
  `rgb(${[red, green, blue].map((part) => Math.round(part * 255)).join(", ")})`;
