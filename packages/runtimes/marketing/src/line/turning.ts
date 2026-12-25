import { isStill, whenNear } from "../lib/films.ts";
import { loadSweep, type Side, type Sweep } from "./sweep.ts";

/** How long the line needs to cross a picture, in seconds. It is as long as in the film. */
const CROSSES = 1.2;

/** A canvas that always shows one picture, and turns into the next one behind the line of light. */
export class Turning {
  readonly #pen: CanvasRenderingContext2D;
  readonly #sweep: Sweep;
  #shown: Side;
  #next: Side | undefined;
  #share = 0;
  #last = 0;
  #frame = 0;
  #isNear = true;

  private constructor(pen: CanvasRenderingContext2D, sweep: Sweep, first: Side) {
    this.#pen = pen;
    this.#sweep = sweep;
    this.#shown = first;
    whenNear(pen.canvas, (near) => {
      this.#isNear = near;
      this.draw();
    });
  }

  /** Nothing without WebGL. */
  static async open(canvas: HTMLCanvasElement, first: Side): Promise<Turning | undefined> {
    const [sweep, pen] = [await loadSweep(), canvas.getContext("2d")];
    return sweep === undefined || pen === null ? undefined : new Turning(pen, sweep, first);
  }

  /** Turns into another picture, or is it at once. One that is on its way already gets there first. */
  to(next: Side, isAtOnce = false): void {
    this.#shown = this.#next ?? this.#shown;
    this.#share = 0;
    if (isAtOnce || isStill()) {
      this.#shown = next;
      this.#next = undefined;
    } else {
      this.#next = next;
    }
    this.draw();
  }

  /** Draws from now on for as long as something moves. */
  draw(): void {
    cancelAnimationFrame(this.#frame);
    this.#last = performance.now();
    this.#frame = requestAnimationFrame(this.#step);
  }

  readonly #step = (now: number): void => {
    const passed = Math.min(0.05, (now - this.#last) / 1000);
    this.#last = now;
    if (this.#next !== undefined) {
      this.#share += passed / CROSSES;
      if (this.#share >= 1) {
        this.#shown = this.#next;
        this.#next = undefined;
        this.#share = 0;
      }
    }
    this.#sweep.draw(this.#pen, this.#shown, this.#next ?? this.#shown, this.#share);
    const isFilm = [this.#shown, this.#next].some((side) => side?.of instanceof HTMLVideoElement && !side.of.paused);
    if (this.#isNear && (isFilm || this.#next !== undefined)) {
      this.#frame = requestAnimationFrame(this.#step);
    }
  };
}
