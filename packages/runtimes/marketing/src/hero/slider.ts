import { isStill } from "../lib/films.ts";
import { clamp } from "../lib/share.ts";

/** How much of the way the slider goes in a second. */
const PACE = 3.4;
/** How long it stays at an end, until somebody takes it, in seconds. */
const STAYS = 4.5;

/** The slider from blobs to detailed at the foot of the opening. It goes to and fro by itself until somebody takes it. */
export class Slider {
  readonly #range: HTMLInputElement;
  readonly #ends: readonly HTMLButtonElement[];
  #now = 0;
  #goal = 0;
  #waited = 0;
  #isTaken = isStill();

  constructor(box: HTMLElement, onUse: () => void) {
    const range = box.querySelector("input");
    if (range === null) {
      throw new Error("The opening has no slider");
    }
    this.#range = range;
    this.#ends = [...box.querySelectorAll<HTMLButtonElement>("[data-to]")];
    range.addEventListener("input", () => {
      this.#isTaken = true;
      this.#now = Number(range.value);
      this.#goal = this.#now;
      this.#say();
      onUse();
    });
    for (const end of this.#ends) {
      end.addEventListener("click", () => {
        this.#isTaken = true;
        this.#goal = Number(end.dataset["to"]);
        if (isStill()) {
          this.#now = this.#goal;
          this.#say();
        }
        onUse();
      });
    }
    this.#say();
  }

  /** How much of the stage is detailed, `passed` seconds later: from 0, where everybody is a blob, to 1. */
  step(passed: number): number {
    if (!this.#isTaken) {
      this.#waited += passed;
      if (this.#waited > STAYS) {
        this.#waited = 0;
        this.#goal = 1 - this.#goal;
      }
    }
    const left = this.#goal - this.#now;
    if (left !== 0) {
      const way = Math.min(Math.abs(left), passed * Math.min(1.1, Math.abs(left) * PACE + 0.05));
      this.#now = clamp(this.#now + Math.sign(left) * way);
      this.#say();
    }
    return this.#now;
  }

  #say(): void {
    this.#range.value = String(this.#now);
    this.#range.style.setProperty("--at", String(this.#now));
    this.#range.setAttribute("aria-valuetext", `${Math.round(this.#now * 100)}% detailed`);
    for (const end of this.#ends) {
      end.toggleAttribute("data-on", Math.abs(Number(end.dataset["to"]) - this.#now) < 0.5);
    }
  }
}
