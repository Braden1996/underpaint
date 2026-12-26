import type { Second } from "@underpaint/overpaint";

import type { Contact, Material } from "./contact.ts";

/** Seconds from and to, on the clock of the film. */
export type Stretch = readonly [from: Second, until: Second];

/** Where something is heard, as the camera sees it. */
export interface Spot {
  /** From -1 at the left edge of the picture to 1 at the right one. */
  readonly side?: number;
  /** Metres from the camera. */
  readonly far?: number;
}

/** A place of the film. Everything that happens in it gets its echo. */
export interface Place {
  readonly name: string;
  /** The second at which the camera enters it. It lasts until the next place. */
  readonly from: Second;
  /** Width, height and length in metres. For a place without walls, give how far away the nearest ones are. */
  readonly size: readonly [width: number, height: number, length: number];
  readonly walls: Material;
  readonly floor?: Material;
  /** A recording of the place itself, which goes round and round under everything. */
  readonly bed?: string;
}

/** A recording to choose from, with what it was made of. */
export interface Recording {
  readonly file: string;
  readonly kind: Contact["kind"] | "debris";
  /** What touches what. One is enough when the other is not known. */
  readonly of: readonly Material[];
  /** The mass of the thing, in kilograms, and its speed, in metres a second, as far as somebody can tell. */
  readonly mass?: number;
  readonly speed?: number;
  /** The seconds at which it hits. Each of them is one sound to choose from. */
  readonly hits?: readonly Second[];
}

/** One piece of music for the whole film. Its beats are laid on the moments of the picture. */
export interface Score {
  readonly file: string;
  readonly key: string;
  /** Beats in a minute, as measured in the recording. */
  readonly tempo: number;
  /** The second of the recording at which its first beat falls. */
  readonly first: Second;
  /** The moments of the film on which a beat has to fall. A few large ones, and not every cut. */
  readonly lands: readonly Second[];
  /** Where the music is held back, as if it came through a wall. It opens slowly towards the end of each stretch. */
  readonly muffled?: readonly Stretch[];
}

/** Somebody speaks. */
export interface Line extends Spot {
  readonly who: string;
  readonly words: string;
  /** The recording of these words. Without it the line is a plan, and cannot be mixed. */
  readonly file?: string;
  /** The second of the film at which the first sound of it is heard. */
  readonly at: Second;
}

/** A sound that no contact makes: steam, a creak, a roar. */
export interface Cue extends Spot {
  readonly file: string;
  readonly at: Second;
  /** What makes it, as somebody sees it in the picture. A sound without a cause is noise. */
  readonly why: string;
  /** With an end it goes on from `at` to there. Without one it rings out. */
  readonly until?: Second;
  /** The second of the recording at which it begins. */
  readonly from?: Second;
  /** Decibels more or less than what is usual. */
  readonly louder?: number;
}

/** The steps, hits and noises that a video model gave to a take, without its music and its voices. */
export interface TakeSound {
  readonly file: string;
  /** The second of the film at which it begins. */
  readonly at: Second;
  /** The second of the file at which it begins. */
  readonly from?: Second;
  /** The second of the film at which it ends. Without it the whole file is heard. */
  readonly until?: Second;
  /** Decibels more or less than the other takes, which are all brought to one strength. */
  readonly louder?: number;
  /**
   * What a separator puts among the voices and that belongs to the film: a roar, a scream. The file is as long as the take's own one, and only the
   * seconds of the film in `during` are heard, so breath and babble stay out.
   */
  readonly cries?: { readonly file: string; readonly during: readonly Stretch[] };
}

/** A drum that beats while somebody is hunted. */
export interface Chase {
  readonly from: Second;
  readonly until: Second;
  /** Seconds from one beat to the next, at its start and at its end. Without it they follow the danger. */
  readonly every?: readonly [first: Second, last: Second];
}

/** What stands in for music where a tune would be wrong: one low sound, a drum and a rise. All of it follows one curve. */
export interface Tension {
  /** How near the danger is over the film: seconds, and 0 (none) to 1 (it has them). At 0 nothing is heard. */
  readonly danger: readonly (readonly [at: Second, near: number])[];
  /** A recording of one low tone or chord that goes on. It opens and grows with the danger. */
  readonly drone?: string | undefined;
  /** One blow of a drum. Several files are struck together, the first one hardest. */
  readonly drum?: readonly string[] | undefined;
  readonly chases?: readonly Chase[];
  /** A sound that swells. The end of each stretch in `rises` is its loudest moment, so end them just before what they lead to. */
  readonly riser?: string | undefined;
  readonly rises?: readonly Stretch[];
}

export interface SoundtrackPlan {
  /** What the whole sound is about, in one sentence. Every choice is measured by it. */
  readonly idea: string;
  readonly seconds: Second;
  readonly places: readonly Place[];
  /** What the takes brought themselves. Where one plays, no contact is made anew. */
  readonly takes?: readonly TakeSound[];
  /** What touches what, and when. The impact log of the scene, or steps and hits that were found in the takes. */
  readonly contacts?: readonly Contact[];
  readonly recordings?: readonly Recording[];
  readonly score?: Score | undefined;
  /** In place of a score, or before there is one. */
  readonly tension?: Tension | undefined;
  /** The sound of the takes as they came, joined as in the cut. The mix is bent towards its balance of deep and bright. */
  readonly tone?: string | undefined;
  /** Who speaks with which voice. */
  readonly voices?: Readonly<Record<string, string>>;
  readonly lines?: readonly Line[];
  readonly cues?: readonly Cue[];
  /** Seconds of near silence, such as the one before the largest moment. */
  readonly silences?: readonly Stretch[];
  /** How loud the film is meant to be over its course: seconds, and decibels under its loudest moment. */
  readonly course?: readonly (readonly [at: Second, decibels: number])[];
}

/** The sound of one film. A file exports it as its default, and `underpaint-soundtrack` reads it. */
export const soundtrack = (plan: SoundtrackPlan): SoundtrackPlan => plan;

/** The place that the camera is in. */
export const placeAt = (places: readonly Place[], at: Second): Place | undefined =>
  places.findLast(({ from }) => from <= at) ?? places.at(0);
