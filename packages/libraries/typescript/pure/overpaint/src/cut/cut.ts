import type { Second } from "../film.ts";
import type { Word } from "../voice.ts";

/** How much a picture gets of its red, green and blue. 1 leaves a colour as it is. */
export type Light = readonly [red: number, green: number, blue: number];

/** Better pictures for a piece of a take. The sound of the take goes on under them. */
export interface Mend {
  readonly file: string;
  /** The piece that they replace, in seconds of the take. */
  readonly at: Second;
  readonly until: Second;
  /** The second of the better file at which the piece begins. */
  readonly from: Second;
}

/** A piece of a take. */
export interface Clip {
  readonly file: string;
  readonly from: Second;
  /** The end of the piece in seconds of the take. Without it the take goes on to its end. */
  readonly until?: Second;
  /** The take begins with the last picture of the one before. That picture is shown once, and nobody sees a join. */
  readonly goesOn: boolean;
  readonly light: Light;
  /** Decibels that its sound gets or loses. */
  readonly louder: number;
  readonly mends: readonly Mend[];
}

/** One look for all takes, which makes one film of them. */
export interface Look {
  /** 1 leaves it as it is. */
  readonly contrast?: number;
  /** 1 leaves it as it is, and 0 is black and white. */
  readonly saturation?: number;
  /** From -1, cold, to 1, warm. */
  readonly warmth?: number;
  /** A colour table of a grading program, as a .cube file. */
  readonly table?: string | undefined;
  /** Grain over everything, from 0 to 1. Takes of different models then look as if one camera had filmed them. */
  readonly grain?: number;
}

export interface CutPlan {
  readonly size: readonly [width: number, height: number];
  /** Pictures in a second. */
  readonly rate: number;
  /** One recording for the whole film. Without it every take brings its own sound. */
  readonly sound?: string | undefined;
  /** Decibels of the sound of the takes under that recording. Without it nobody hears them. */
  readonly under?: number;
  /** What is said, in seconds of the whole film. With it the check finds words that a cut breaks. */
  readonly voice?: readonly Word[];
  readonly look?: Look;
  /** How loud the film is, in LUFS. Platforms on the web play films at -14. */
  readonly loudness?: number;
}

/** A whole film, made of takes. */
export interface Cut {
  readonly plan: CutPlan;
  readonly clips: readonly Clip[];
}

/** Writes a film out of takes. A file exports one as its default, and `overpaint check`, `joins` and `render` read it. */
export const cut = (plan: CutPlan, ...clips: readonly Clip[]): Cut => ({ plan, clips });

/** A take, or a piece of one. */
export const clip = (file: string, more: Partial<Omit<Clip, "file">> = {}): Clip => ({
  file,
  from: 0,
  goesOn: false,
  light: [1, 1, 1],
  louder: 0,
  mends: [],
  ...more,
});

/** Better pictures from another file for a piece of a take: `mend("hand.mp4", { at: 3, until: 4.5 })`. */
export const mend = (file: string, piece: Omit<Mend, "file" | "from"> & { readonly from?: Second }): Mend => ({
  file,
  from: 0,
  ...piece,
});
