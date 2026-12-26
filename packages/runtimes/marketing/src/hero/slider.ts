import { isStill } from "../lib/films.ts";
import { type Handle, LOOKS, lookAt, type Pair, PAIRS, pressed, pulled } from "./look.ts";

/** How much of the way a handle goes in a second. */
const PACE = 3.4;
/** How long a pair stays until somebody takes a handle, in seconds. */
const STAYS = 4.5;

/** A place on the way to another one, `passed` seconds later: slower toward the end. */
function toward(now: number, goal: number, passed: number): number {
  const left = goal - now;
  const way = Math.min(Math.abs(left), passed * Math.min(1.1, Math.abs(left) * PACE + 0.05));
  return now + Math.sign(left) * way;
}

/**
 * The control at the foot of the opening: one track with three looks, and two handles on it. One is what the stage behind the
 * glass shows, and the other what is seen through the glass. It goes through the three pairs by itself until somebody takes it.
 */
export class Slider {
  readonly #box: HTMLElement;
  readonly #ranges: Readonly<Record<Handle, HTMLInputElement>>;
  readonly #names: readonly HTMLButtonElement[];
  #now: Pair = PAIRS[0];
  #goal: Pair = PAIRS[0];
  #turn = 0;
  #waited = 0;
  #isTaken = isStill();

  constructor(box: HTMLElement, onUse: () => void) {
    const [stage, glass] = box.querySelectorAll("input");
    if (stage === undefined || glass === undefined) {
      throw new Error("The opening has no slider");
    }
    this.#box = box;
    this.#ranges = { stage, glass };
    this.#names = [...box.querySelectorAll<HTMLButtonElement>("[data-to]")];
    for (const handle of ["stage", "glass"] as const) {
      const range = this.#ranges[handle];
      range.addEventListener("input", () => {
        this.#isTaken = true;
        this.#now = pulled(this.#now, handle, Number(range.value));
        this.#goal = this.#now;
        this.#say();
        onUse();
      });
    }
    for (const name of this.#names) {
      name.addEventListener("click", () => {
        this.#isTaken = true;
        // A handle that was left between two looks counts as being at the nearer one.
        const { stage: behind, glass: through } = this.#goal;
        this.#goal = pressed({ stage: Math.round(behind), glass: Math.round(through) }, Number(name.dataset["to"]));
        if (isStill()) {
          this.#now = this.#goal;
          this.#say();
        }
        onUse();
      });
    }
    this.#say();
  }

  /** Where the two handles are, `passed` seconds later. */
  step(passed: number): Pair {
    if (!this.#isTaken) {
      this.#waited += passed;
      if (this.#waited > STAYS) {
        this.#waited = 0;
        this.#turn = (this.#turn + 1) % PAIRS.length;
        this.#goal = PAIRS[this.#turn] ?? PAIRS[0];
      }
    }
    const { stage, glass } = this.#now;
    if (stage !== this.#goal.stage || glass !== this.#goal.glass) {
      this.#now = {
        stage: toward(stage, this.#goal.stage, passed),
        glass: toward(glass, this.#goal.glass, passed),
      };
      this.#say();
    }
    return this.#now;
  }

  #say(): void {
    for (const handle of ["stage", "glass"] as const) {
      const place = this.#now[handle];
      const range = this.#ranges[handle];
      range.value = String(place);
      range.setAttribute("aria-valuetext", lookAt(place));
      this.#box.style.setProperty(`--${handle}`, String(place / (LOOKS.length - 1)));
    }
    const shown = new Set([lookAt(this.#now.stage), lookAt(this.#now.glass)]);
    for (const [index, name] of this.#names.entries()) {
      name.toggleAttribute("data-on", shown.has(LOOKS[index] ?? ""));
    }
  }
}
