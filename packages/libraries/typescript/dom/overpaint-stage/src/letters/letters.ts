import { type Film, type Letter, RESTS, type Second } from "@underpaint/overpaint";

import type { Letter as LetterFrame } from "./frame.ts";
import { smooth } from "./math.ts";
import type { Pictures } from "./page.ts";
import { open } from "./print.ts";
import { FRAMES_PER_SECOND } from "./sets.ts";

/** Frames in which the film behind goes out of focus. */
const LEAVES = 12;

/** How old a page is and what is left of it, in whole frames, because fire goes from one frame to the next. */
const clockOf = ({ at, until }: Letter, time: Second): readonly [age: number, left: number] => [
  Math.max(0, Math.round((time - at) * FRAMES_PER_SECOND)),
  Math.max(0, Math.round((until - time) * FRAMES_PER_SECOND)),
];

/** How far a page takes the attention from the film behind it, from 0 to 1. */
export function behind(letter: Letter, time: Second): number {
  const { at, until, ending, paragraphs } = letter;
  if (time < at || time >= until) {
    return 0;
  }
  const [age, left] = clockOf(letter, time);
  const total = age + left;
  const read = ((paragraphs.at(-1)?.at(-1)?.end ?? at) - at + RESTS) * FRAMES_PER_SECOND;
  // While the page burns or flies away, there is something to see behind it again.
  const [clears, takes] = ending === "lower" ? [total - LEAVES, LEAVES] : [read, Math.max(1, (total - read) * 0.55)];
  return smooth((age + 1) / LEAVES) * (1 - smooth((age - clears) / takes));
}

/** A letter over a film. A page that burns needs the frames before it, and draws them by itself. */
export class Letters {
  readonly canvas: HTMLCanvasElement;
  readonly #print: (letter: LetterFrame) => void;
  readonly #pages = new Map<Letter, Omit<LetterFrame, "age" | "behind" | "left">>();

  constructor({ size }: Film, pictures: Pictures) {
    this.canvas = document.createElement("canvas");
    [this.canvas.width, this.canvas.height] = size;
    this.#print = open(this.canvas, pictures);
  }

  #pageOf(letter: Letter): Omit<LetterFrame, "age" | "behind" | "left"> {
    const { at, paper, hand, head, paragraphs, stains, ending, through } = letter;
    const known = this.#pages.get(letter) ?? {
      paper,
      hand,
      ending,
      paragraphs: paragraphs.map((words) =>
        words.map(({ word, start, end, feeling }) => {
          const from = Math.max(0, (start - at) * FRAMES_PER_SECOND);
          // A long word at the end of a sentence would otherwise glow through the pause after it.
          const to = Math.min(Math.max(from + 1, (end - at) * FRAMES_PER_SECOND), from + 5 + 1.6 * word.length);
          return { text: word, from, to, key: feeling };
        }),
      ),
      marks: stains.map(({ kind, at: [x, y], size, strength = 1 }) => ({ kind, x, y, size, strength })),
      head,
      through,
    };
    this.#pages.set(letter, known);
    return known;
  }

  /** Draws the page on the clear canvas. */
  draw(letter: Letter, time: Second): void {
    const [age, left] = clockOf(letter, time);
    this.#print({ ...this.#pageOf(letter), age, left, behind: behind(letter, time) });
  }
}
