import { lookOf, type Turning, turn } from "./change.ts";
import type { Letter } from "./paint.ts";
import { stepAt } from "./time.ts";

/** Lines of letters that stand there from a second on. */
interface WordStep {
  readonly at: number;
  readonly lines: readonly (readonly Letter[])[];
}

interface Placed {
  readonly letter: Turning;
  readonly line: number;
  readonly element: HTMLElement;
}

/** Lines that turn into other lines. Every letter is an element of its own, and how it looks follows from the second alone. */
export class Words {
  readonly #host: HTMLElement;
  readonly #steps: readonly WordStep[];
  #shown: WordStep | undefined;
  #placed: readonly Placed[] = [];

  constructor(host: HTMLElement, steps: readonly WordStep[]) {
    this.#host = host;
    this.#steps = steps;
  }

  draw(time: number): void {
    const [now, before] = stepAt(this.#steps, time);
    if (now !== this.#shown) {
      this.#shown = now;
      this.#place(before?.lines ?? [], now?.lines ?? []);
    }
    for (const { letter, line, element } of this.#placed) {
      const { column, opacity, blur } = lookOf(letter, time - (now?.at ?? 0), line);
      element.style.left = `${column.toFixed(3)}ch`;
      element.style.opacity = opacity.toFixed(3);
      element.style.filter = blur < 0.05 ? "none" : `blur(${blur.toFixed(2)}px)`;
    }
  }

  #place(from: WordStep["lines"], to: WordStep["lines"]): void {
    const count = Math.max(from.length, to.length);
    // Only lines that change take their turn, so one changed line starts at once.
    let changed = 0;
    this.#placed = Array.from({ length: count }, (_, row) => {
      const letters = turn(from[row] ?? [], to[row] ?? []);
      const line = changed;
      changed += letters.some((letter) => letter.from === undefined || letter.to === undefined) ? 1 : 0;
      return letters.map((letter): Placed => {
        const element = document.createElement("span");
        element.className = `letter ${letter.kind}`;
        element.textContent = letter.text;
        element.style.top = `calc(${row} * var(--row))`;
        return { letter, line, element };
      });
    }).flat();
    this.#host.replaceChildren(...this.#placed.map(({ element }) => element));
  }
}
