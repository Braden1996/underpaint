// Printed from the schema. Do not change this file: run `underpaint init` again after an update.
import type { Preferences } from "./schema-language.ts";

/** Somebody or something in the library. */
export interface Entry {
  id: string;
  kind: Kind;
  /** What is the same in every version. It goes into every request, word for word. */
  look: string;
  /** What went wrong before, or would be wrong. */
  avoid?: string[];
  /** What must be true in every picture: "the scar is on her left hand". */
  keep?: string[];
  /** Pictures that hold for every version, such as a face. */
  pictures?: Reference[];
  /** Outfits and ages of a person, states of a prop, hours and weather of a set, by their names. */
  versions?: Record<string, Version>;
}

/** What something in the library is. */
export type Kind =
  | "prop"
  /** Somebody whom the viewer has to know again. */
  | "character"
  /** A group of people whom nobody has to know again. Its versions are different faces and clothes. */
  | "extras"
  /** A place with everything that stands in it. */
  | "set";

/** How a picture was made, so that somebody can make the next one. */
export interface Made {
  /** What it cost, with the unit: "2 credits". */
  cost?: string;
  /** The pictures that it was made from. */
  from?: string[];
  prompt?: string;
  /** The model and its settings, or the camera. */
  with?: string;
}

/** A scene with a setting or a style of its own. It says only what differs from its sequence. */
export interface Own {
  file: string;
  /** The scene file itself can override each of these preferences. */
  filmLanguage?: Preferences;
  setting?: Setting;
  style?: Style;
}

/** A scene in its place in the movie: the name of its file, or the name with what only this scene has. */
export type Placed = string | Own;

/** One picture, with one job. It shows one view: a model copies a page of several views as a grid. */
export interface Reference {
  /** Its path from the movie file. */
  file: string;
  shows: Shows;
  /** Whether it goes to a video model. Without it, the picture is only a try. */
  chosen?: boolean;
  made?: Made;
  note?: string;
}

/** Scenes that follow each other and share a setting. */
export interface Sequence {
  id: string;
  scenes: Placed[];
  /** Only the directing preferences that change in this sequence. */
  filmLanguage?: Preferences;
  setting?: Setting;
  /** Only what differs from the style of the movie. */
  style?: Style;
}

/** Where and when something happens. */
export interface Setting {
  /** The time of the day and of the year. */
  hour?: string;
  pictures?: Reference[];
  place?: string;
  sky?: string;
  weather?: string;
}

/** The one job of a picture. */
export type Shows =
  | "back"
  | "place"
  | "sky"
  /** Who it is. */
  | "face"
  /** All of it, from the front: the build and the clothes. */
  | "whole"
  /** One part from close by. */
  | "detail"
  /** A finished frame of the film, in the shape of the film. */
  | "frame";

/** How a movie is made and photographed, whatever it shows. Underpaint suggests none of it. Say what a camera crew would have to know, and leave out what does not matter. */
export interface Style {
  /** What must never be in it. For whoever makes a picture. It does not go to a video model, which often films what it is told to leave out. */
  avoid?: string;
  /** The few colours, and how strong they are. */
  colour?: string;
  /** The lenses and how the camera is held. */
  lens?: string;
  /** Where the light comes from, and how hard it is. */
  light?: string;
  /** What the film is made of: "live action on 16 mm film", "stop motion with felt puppets". */
  medium?: string;
  /** Frames that show the style. */
  pictures?: Reference[];
  /** Grain, skin, cloth, dust: what surfaces look like up close. */
  texture?: string;
}

/** One way that somebody or something looks. */
export interface Version {
  /** Only what this version adds: the clothes, the broken seal, the snow. */
  look: string;
  pictures?: Reference[];
}
