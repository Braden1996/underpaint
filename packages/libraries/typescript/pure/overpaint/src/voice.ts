import type { Film, Second, Span } from "./film.ts";

/** A word and when it is said. `underpaint words <recording> <script.txt> --json` gives a list of them. */
export interface Word {
  readonly word: string;
  readonly start: Second;
  readonly end: Second;
  readonly doubtful?: boolean;
}

/** What a word means to somebody who listens. It decides its colour, and only such a word glows. */
export type Feeling = "anger" | "danger" | "gain" | "love" | "name" | "sorrow";

/** Words that stand in the picture together. */
export interface Page extends Span {
  readonly words: readonly Word[];
}

/** The most letters of a caption, which fill two lines. */
export const MOST_LETTERS = { wide: 84, tall: 30 } as const;
/** A silence after which a caption goes away. */
const PAUSE = 0.45;
/** Seconds that a caption stays after its last word. */
const REST = 0.4;

/** Without signs, so that "wall." is the word "wall". */
export const plainOf = (word: string): string => word.toLowerCase().replaceAll(/[^\p{L}\p{N}]/gu, "");

export const lettersOf = (words: readonly Word[]): number => words.map(({ word }) => word).join(" ").length;

/** Finds the words of a line in a recording, so that anything can begin when they are said: `said(voice, "the wall falls").start`. */
export function said(
  voice: readonly Word[],
  line: string,
): { readonly start: Second; readonly end: Second; readonly words: readonly Word[] } {
  const wanted = line.split(/\s+/u).map(plainOf).filter(Boolean);
  const from = voice.findIndex((_, index) =>
    wanted.every((word, step) => plainOf(voice.at(index + step)?.word ?? "") === word),
  );
  const words = from < 0 ? [] : voice.slice(from, from + wanted.length);
  const [first, last] = [words.at(0), words.at(-1)];
  if (first === undefined || last === undefined) {
    throw new Error(`nobody says "${line}" in this recording`);
  }
  return { start: first.start, end: last.end, words };
}

/** The words of a recording in the pieces in which it is said: a new one after a sentence or a pause. */
function sentencesOf(words: readonly Word[]): readonly (readonly Word[])[] {
  const sentences: Word[][] = [];
  for (const word of words) {
    const sentence = sentences.at(-1);
    const before = sentence?.at(-1);
    if (
      sentence !== undefined &&
      before !== undefined &&
      word.start - before.end < PAUSE &&
      !/[.!?]["')\]]?$/u.test(before.word)
    ) {
      sentence.push(word);
    } else {
      sentences.push([word]);
    }
  }
  return sentences;
}

/** Fills pages with words, up to so many letters on each. */
function filled(words: readonly Word[], most: number): readonly (readonly Word[])[] {
  const pages: Word[][] = [];
  for (const word of words) {
    const page = pages.at(-1);
    if (page !== undefined && lettersOf([...page, word]) <= most) {
      page.push(word);
    } else {
      pages.push([word]);
    }
  }
  return pages;
}

/** As few pages as a sentence needs, and as even as they can be, so no word is left alone on the last one. */
function evenly(sentence: readonly Word[], most: number): readonly (readonly Word[])[] {
  const least = filled(sentence, most);
  for (let letters = Math.ceil(lettersOf(sentence) / least.length); letters < most; letters += 1) {
    const pages = filled(sentence, letters);
    if (pages.length <= least.length) {
      return pages;
    }
  }
  return least;
}

/** Puts the words of a recording on pages: a new one after a sentence or a pause, and when one is full. */
export function pagesOf(words: readonly Word[], { size: [width, height] }: Film): readonly Page[] {
  const most = MOST_LETTERS[width >= height ? "wide" : "tall"];
  const pages = sentencesOf(words).flatMap((sentence) => evenly(sentence, most));
  return pages.map((page, index) => {
    const [at, end] = [page.at(0)?.start ?? 0, page.at(-1)?.end ?? 0];
    const next = pages.at(index + 1)?.at(0)?.start ?? Number.POSITIVE_INFINITY;
    return { at, until: Math.min(end + REST, next), words: page };
  });
}
