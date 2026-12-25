import { begin } from "../lib/begin.ts";
import { isStill } from "../lib/films.ts";
import { loadWobble, passed } from "./edge.ts";
import { Light } from "./light.ts";
import { frontAt } from "./line.ts";

/** How long the line needs to cross a picture, in milliseconds. It is as long as in the film. */
const CROSSES = 1200;

/** Waits until every picture of a layer can be drawn. One that does not come must not hold up the rest. */
async function ready(layer: HTMLElement): Promise<void> {
  await Promise.allSettled(
    [...layer.querySelectorAll("img")].map(async (picture) => {
      picture.loading = "eager";
      await picture.decode();
    }),
  );
}

/**
 * Layers that lie on top of each other, of which one shows. The next one comes in behind the line of light: it is laid over
 * the one that shows and cut along the line, so there is a picture everywhere at any moment.
 */
export class Cut {
  readonly #light: Light | undefined;
  #shown: HTMLElement;
  #next: HTMLElement | undefined;
  #asked = 0;
  #frame = 0;

  constructor(box: HTMLElement, first: HTMLElement) {
    this.#shown = first;
    this.#light = Light.over(box);
    first.dataset["shown"] = "";
    if (this.#light !== undefined) {
      begin(this.#light.load());
    }
    begin(loadWobble());
  }

  /** The layer that shows, or that is on its way. */
  get goal(): HTMLElement {
    return this.#next ?? this.#shown;
  }

  /** Turns into another layer. Answers with whether it got there: somebody may ask for another one meanwhile. */
  async to(layer: HTMLElement): Promise<boolean> {
    this.#asked += 1;
    const asked = this.#asked;
    const [wobble] = await Promise.all([loadWobble(), ready(layer)]);
    if (asked !== this.#asked) {
      return false;
    }
    // One that is still on its way gets there now, so that the new one has a whole picture under it.
    this.#arrive();
    if (layer === this.#shown) {
      return true;
    }
    this.#next = layer;
    layer.style.clipPath = passed(wobble, frontAt(0), 0);
    layer.dataset["next"] = "";
    if (isStill()) {
      this.#arrive();
      return true;
    }
    const arrived = await new Promise<boolean>((resolve) => {
      const start = performance.now();
      const step = (now: number): void => {
        if (this.#next !== layer) {
          resolve(false);
          return;
        }
        const share = Math.min(1, (now - start) / CROSSES);
        const time = (now / 1000) % 1000;
        layer.style.clipPath = passed(wobble, frontAt(Math.max(0, share)), time);
        this.#light?.draw(share, time);
        if (share >= 1) {
          this.#arrive();
          resolve(true);
        } else {
          this.#frame = requestAnimationFrame(step);
        }
      };
      this.#frame = requestAnimationFrame(step);
    });
    return arrived;
  }

  #arrive(): void {
    cancelAnimationFrame(this.#frame);
    this.#light?.draw(1, 0);
    if (this.#next === undefined) {
      return;
    }
    delete this.#shown.dataset["shown"];
    this.#shown = this.#next;
    this.#next = undefined;
    this.#shown.dataset["shown"] = "";
    delete this.#shown.dataset["next"];
    this.#shown.style.clipPath = "";
  }
}
