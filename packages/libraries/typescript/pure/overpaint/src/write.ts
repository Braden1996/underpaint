import type { Second } from "./film.ts";
import type { Captions, Ending, Letter, Note, Panel, Title, Written } from "./layers.ts";
import { type Feeling, plainOf, type Word } from "./voice.ts";

/** Seconds that a page takes to come up before somebody can read it. */
const RISES = 0.6;
/** Words that somebody reads in a second when no recording says it. */
const READS = 2.6;
/** Seconds that each ending takes. */
const ENDS: Readonly<Record<Ending, number>> = { burn: 4.2, dive: 2.75, lower: 0.5, throw: 3.2 };
/** Seconds between the last word and the ending. */
export const RESTS = 0.15;

type Told<Part, Given extends keyof Part> = Omit<Part, "kind" | Given>;

/** Captions of a recording. They follow the voice, so they have no times of their own. */
export const captions = (words: readonly Word[], feelings: Readonly<Record<string, Feeling>> = {}): Captions => ({
  kind: "captions",
  words,
  feelings,
});

/** A place, a time or a person. */
export const title = (name: string, more: Told<Title, "name">): Title => ({ kind: "title", name, ...more });

/** One true sentence that the voice leaves out. */
export const note = (text: string, more: Told<Note, "text">): Note => ({ kind: "note", text, ...more });

/** A glass panel with code in it. */
export const panel = (name: string, more: Omit<Told<Panel, "name">, "first"> & { readonly first?: number }): Panel => ({
  kind: "panel",
  name,
  first: 1,
  ...more,
});

export interface LetterPlan extends Partial<Pick<Letter, "hand" | "head" | "paper" | "stains" | "through">> {
  readonly at: Second;
  /** The recording in which it is read. Without one it is read at an even pace. */
  readonly voice?: readonly Word[];
  /** Words that carry it, by how they are written. */
  readonly feelings?: Readonly<Record<string, Feeling>>;
  readonly ending?: Ending;
  /** Seconds that it stays after its last word. */
  readonly rest?: number;
}

/** A page that is read word by word. It ends by itself when it was read, so it has no `until`. */
export function letter(paragraphs: readonly string[], plan: LetterPlan): Letter {
  const { at, voice, feelings = {}, ending = "lower", rest = 0.8, ...look } = plan;
  const count = paragraphs.map((text) => text.split(/\s+/u).filter(Boolean));
  const spoken = voice?.filter(({ start }) => start >= at);
  let index = 0;
  const read = (word: string): Written => {
    const heard = spoken?.at(index);
    if (spoken !== undefined && plainOf(heard?.word ?? "") !== plainOf(word)) {
      throw new Error(`the recording does not say "${word}" of this letter after ${at} s`);
    }
    const start = heard?.start ?? at + RISES + index / READS;
    index += 1;
    const feeling = feelings[word] ?? feelings[plainOf(word)];
    return { word, start, end: heard?.end ?? start + 0.8 / READS, feeling };
  };
  const pages = count.map((words) => words.map(read));
  const last = pages.at(-1)?.at(-1)?.end ?? at;
  // Only a page that is put away can wait. The other endings follow the last word.
  const until = last + RESTS + ENDS[ending] + (ending === "lower" ? rest : 0);
  return { kind: "letter", at, until, paper: "scrap", hand: "pen", stains: [], ending, paragraphs: pages, ...look };
}
