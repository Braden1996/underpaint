import coverage from "../assets/films/coverage.mp4?url";
import { isStill, loadFilm, play, whenNear } from "../lib/films.ts";
import { loadSweep } from "../line/sweep.ts";
import { LASTS } from "./setups.ts";

/** How long the line needs to cross the picture, in seconds. */
const CROSSES = 1.2;
/** The film leaves a set-up this long before its cut, so that no frame of the next one shows, in seconds. */
const BEFORE = 0.06;

/** Shows one set-up of the coverage at a time. The next one comes in behind the line of light. */
export class Monitor {
  readonly #video: HTMLVideoElement;
  readonly #draw: (from: HTMLCanvasElement, share: number) => void;
  readonly #held: HTMLCanvasElement;
  readonly #canvas: HTMLCanvasElement;
  readonly #onEnd: () => void;
  #shown = 0;
  #share = 1;
  #isSeeking = false;
  #isNear = false;
  #last = 0;
  #frame = 0;

  private constructor(
    canvas: HTMLCanvasElement,
    video: HTMLVideoElement,
    draw: (from: HTMLCanvasElement, share: number) => void,
    onEnd: () => void,
  ) {
    this.#canvas = canvas;
    this.#video = video;
    this.#draw = draw;
    this.#onEnd = onEnd;
    this.#held = document.createElement("canvas");
    [this.#held.width, this.#held.height] = [canvas.width, canvas.height];
    video.addEventListener("seeked", () => {
      this.#isSeeking = false;
      this.#wake();
    });
    whenNear(canvas, (near) => {
      this.#isNear = near;
      if (near && !isStill()) {
        play(video);
      } else {
        video.pause();
      }
      this.#wake();
    });
  }

  /** `onEnd` is called each time that a set-up has played to its end. Nothing without WebGL. */
  static async open(canvas: HTMLCanvasElement, onEnd: () => void): Promise<Monitor | undefined> {
    const video = document.createElement("video");
    video.muted = true;
    video.playsInline = true;
    const [sweep] = await Promise.all([loadSweep(), loadFilm(video, coverage)]);
    const pen = canvas.getContext("2d");
    if (sweep === undefined || pen === null) {
      return undefined;
    }
    return new Monitor(
      canvas,
      video,
      (from, share) => {
        sweep.draw(pen, { of: from }, { of: video }, share);
      },
      onEnd,
    );
  }

  /** Turns to another set-up, or starts the same one again. */
  to(index: number): void {
    if (index !== this.#shown) {
      // What shows now stays on one side of the line while the film is somewhere else already.
      this.#held.getContext("2d")?.drawImage(this.#canvas, 0, 0);
      this.#share = isStill() ? 1 : 0;
    }
    this.#shown = index;
    this.#isSeeking = true;
    this.#video.currentTime = index * LASTS + (isStill() ? LASTS / 2 : BEFORE);
    if (this.#isNear && !isStill()) {
      play(this.#video);
    }
  }

  #wake(): void {
    cancelAnimationFrame(this.#frame);
    this.#last = performance.now();
    this.#frame = requestAnimationFrame(this.#step);
  }

  readonly #step = (now: number): void => {
    const passed = Math.min(0.05, (now - this.#last) / 1000);
    this.#last = now;
    if (!this.#isSeeking && this.#video.readyState >= HTMLMediaElement.HAVE_CURRENT_DATA) {
      this.#share = Math.min(1, this.#share + passed / CROSSES);
      this.#draw(this.#held, this.#share);
      if (this.#video.currentTime > (this.#shown + 1) * LASTS - BEFORE || this.#video.ended) {
        this.#onEnd();
      }
    }
    if (this.#isNear && !isStill()) {
      this.#frame = requestAnimationFrame(this.#step);
    }
  };
}
