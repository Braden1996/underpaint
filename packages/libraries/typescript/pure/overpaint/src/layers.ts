import type { Place, Second, Span } from "./film.ts";
import type { Feeling, Word } from "./voice.ts";

/** What is said, as it is said. A wide film gets two quiet lines at the bottom, and a tall one gets words that light up with the voice. */
export interface Captions {
  readonly kind: "captions";
  readonly words: readonly Word[];
  /** Words that carry a line, by how they are written. One or two in a whole film. */
  readonly feelings: Readonly<Record<string, Feeling>>;
}

/** A place, a time or a person, the first time the story needs it. */
export interface Title extends Span {
  readonly kind: "title";
  readonly name: string;
  /** One small line below it. */
  readonly under?: string;
}

/** One true sentence that the voice leaves out. */
export interface Note extends Span {
  readonly kind: "note";
  readonly text: string;
}

export type Tone = "error" | "good" | "quiet";

/** The code that stands in a panel from a second on. */
export interface CodeStep {
  readonly at: Second;
  readonly lines: readonly string[];
}

/** What the foot of a panel says from a second on. */
export interface FootStep {
  readonly at: Second;
  readonly tone: Tone;
  readonly says: string;
  /** Stands at the other end of the foot. */
  readonly count?: string;
  /** More about it, in a second line. The foot opens for it. */
  readonly more?: string;
  /** The piece of code that it is about. The colour starts there, and an error is underlined there. */
  readonly about?: string;
}

/** A glass panel with one file in it, and a foot in which a check answers. */
export interface Panel {
  readonly kind: "panel";
  readonly name: string;
  readonly place: Place;
  readonly width: number;
  /** The number of the first line. */
  readonly first: number;
  readonly code: readonly CodeStep[];
  readonly foot: readonly FootStep[];
  readonly until: Second;
}

export type Paper = "old" | "royal" | "scrap";
export type Stain = "blood" | "ink" | "mug";
/** How a letter goes: it is put away, burns, is crumpled and thrown, or the camera flies through one of its words. */
export type Ending = "burn" | "dive" | "lower" | "throw";

/** A word on a page and when it is read. */
export interface Written extends Word {
  readonly feeling: Feeling | undefined;
}

/** A page that somebody holds up, reads and gets rid of. */
export interface Letter extends Span {
  readonly kind: "letter";
  readonly paper: Paper;
  /** Written with a pen, or printed. */
  readonly hand: "pen" | "press";
  /** Small print at the top that nobody reads. */
  readonly head?: string;
  readonly paragraphs: readonly (readonly Written[])[];
  readonly stains: readonly {
    readonly kind: Stain;
    readonly at: readonly [across: number, down: number];
    readonly size: number;
    readonly strength?: number;
  }[];
  readonly ending: Ending;
  /** The word that the camera flies through. */
  readonly through?: string;
}

/** Everything that Overpaint can draw by itself. */
export type Layer = Captions | Letter | Note | Panel | Title;

/** A layer that a project draws itself. The package that draws, `@underpaint/overpaint-stage`, says what it has to bring. */
export interface OwnLayer extends Span {
  readonly kind: "own";
  readonly name: string;
}
