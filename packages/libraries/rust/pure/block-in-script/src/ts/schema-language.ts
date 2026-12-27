// Printed from the schema. Do not change this file: run `underpaint init` again after an update.

/** What should draw the eye. Withhold keeps the subject back until the end of the interval. */
export type Attention = "face" | "detail" | "action" | "space" | "withhold";

/** Seconds on the performance clock. A cut exactly at either end leaves a hold intact. */
export interface Beat {
  id: string;
  /** First second of the performance to consider. */
  from: number;
  /** First second outside this beat. Use an actor's clock so it follows the performance. */
  until: number;
  attention?: Attention;
  genre?: Genre;
  /** The person responding in an exchange or sharing the view. */
  listener?: string;
  motion?: CameraMotion;
  purpose?: Purpose;
  rhythm?: Rhythm;
  /** Pass [] to clear an inherited blend. No genre or profile is required. */
  styles?: Blend[];
  /** The person or prop whose part of the story matters here. */
  subject?: string;
  variation?: Variation;
  viewpoint?: Viewpoint;
  /** A private note for the director. Never parsed or sent to a video model. */
  why?: string;
}

/** Relative influence within a blend. A missing weight counts as one. */
export interface Blend {
  name: Profile;
  weight?: number;
}

/** The desired movement of the camera, independent of the actors. */
export type CameraMotion = "still" | "drift" | "follow" | "surge";

/** What a viewer should experience. Beats may overlap and need no corresponding cut. */
export interface FilmLanguage {
  attention?: Attention;
  beats?: Beat[];
  genre?: Genre;
  motion?: CameraMotion;
  rhythm?: Rhythm;
  /** Pass [] to clear an inherited blend. No genre or profile is required. */
  styles?: Blend[];
  variation?: Variation;
  viewpoint?: Viewpoint;
}

/** Break a tie between otherwise equal treatments. Omit when unknown. */
export type Genre =
  | "drama"
  | "comedy"
  | "thriller"
  | "horror"
  | "action"
  | "adventure"
  | "romance"
  | "fantasy"
  | "documentary"
  | "western"
  | "mystery"
  | "scifi";

/** A broad directing preference. A local intention takes priority. */
export type Profile =
  | "intimate"
  | "observational"
  | "contemplative"
  | "melancholic"
  | "classical"
  | "theatrical"
  | "naturalistic"
  | "documentary"
  | "formalistic"
  | "expressionistic"
  | "dreamlike"
  | "surreal"
  | "kinetic"
  | "immersive"
  | "epic"
  | "heroic"
  | "suspenseful"
  | "paranoid"
  | "claustrophobic"
  | "visceral"
  | "deadpan"
  | "playful"
  | "romantic"
  | "frenetic";

/** What the viewer should have time to understand. */
export type Purpose = "reaction" | "reveal" | "exchange" | "pursuit" | "action" | "settling";

/** Hold asks for one continuous view. Fragment welcomes an interruption. */
export type Rhythm = "hold" | "fragment" | "accelerate" | "settle" | "steady";

/** Ask for contrast with the previous beat or preserve a repeated motif. */
export type Variation = "vary" | "repeat";

/** Whose experience should shape the shot. For a shared view name the listener too. */
export type Viewpoint = "single" | "shared" | "subjective" | "observer";

/** A local value replaces the same field inherited from the movie, sequence or placement. */
export interface Preferences {
  attention?: Attention;
  genre?: Genre;
  motion?: CameraMotion;
  rhythm?: Rhythm;
  /** Pass [] to clear an inherited blend. No genre or profile is required. */
  styles?: Blend[];
  variation?: Variation;
  viewpoint?: Viewpoint;
}
