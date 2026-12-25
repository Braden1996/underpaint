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
  start: number;
  end: number;
  deeds: Deed[];
  sights: Sight[];
}

/** Where everybody and everything is during one shot. */
export interface Track {
  /** The names of the parts of each body. */
  parts: string[][];
  frames: Frame[];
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
  /** Whether a video model needs a picture of it. The others are for whoever reads the storyboard. */
  paint: boolean;
  people: string[];
}

interface Finding {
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
  /** What it belongs to: a person who wears it, or a thing that it is a part of. */
  on?: string;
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
}

export interface Performer {
  id: string;
  height: number;
  look?: string;
  build?: { head?: number; wide?: number };
  wears?: { cut?: string; head?: string; top?: string; legs?: string; hair?: string; skin?: string };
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
export const heardAs = ({ caption, like, file }: Heard): string => caption ?? (like.join(", ") || file) ?? "sound";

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

export const css = ([red, green, blue]: Triple): string =>
  `rgb(${[red, green, blue].map((part) => Math.round(part * 255)).join(" ")})`;

export const pictureOf = (desk: Desk, of: string): string | undefined =>
  desk.pictures.find((picture) => picture.of === of)?.file;
