import { LinearFilter, SRGBColorSpace, type Texture, TextureLoader } from "three";

import type { Glass } from "../stage/glass.ts";

/** How long a film stays in the glass before the next one comes, in seconds. */
const STAYS = 5.5;
const WIPES = 1.1;

/** Which film the glass shows. The buttons choose one, and until somebody does they take turns. */
export class Films {
  readonly #films: readonly Texture[];
  readonly #buttons: readonly HTMLButtonElement[];
  #shown = 0;
  #next: number | undefined;
  #turn = 0;
  #waited: number | undefined = 0;

  constructor(buttons: readonly HTMLButtonElement[], onLoad: () => void) {
    const loader = new TextureLoader();
    this.#buttons = buttons;
    this.#films = buttons.map((button, index) => {
      const film = loader.load(button.dataset["film"] ?? "", onLoad);
      film.colorSpace = SRGBColorSpace;
      film.minFilter = LinearFilter;
      film.generateMipmaps = false;
      button.addEventListener("click", () => {
        this.#waited = undefined;
        this.#go(index);
        onLoad();
      });
      return film;
    });
  }

  get first(): Texture {
    const [film] = this.#films;
    if (film === undefined) {
      throw new Error("The opening has no film for its glass");
    }
    return film;
  }

  #go(index: number): void {
    this.#shown = this.#next ?? this.#shown;
    this.#next = index;
    this.#turn = 0;
    for (const [place, button] of this.#buttons.entries()) {
      button.setAttribute("aria-pressed", String(place === index));
    }
  }

  /** `passed` seconds later. It says whether a film is on its way in. */
  step(glass: Glass, passed: number, mayTurn: boolean, isStill: boolean): boolean {
    if (this.#next !== undefined) {
      this.#turn = isStill ? 1 : Math.min(1, this.#turn + passed / WIPES);
    } else if (mayTurn && !isStill && this.#waited !== undefined) {
      this.#waited += passed;
      if (this.#waited > STAYS) {
        this.#waited = 0;
        this.#go((this.#shown + 1) % this.#films.length);
      }
    }
    const film = this.#films[this.#shown] ?? this.first;
    glass.films(film, this.#films[this.#next ?? this.#shown] ?? film, this.#turn);
    if (this.#turn === 1) {
      this.#shown = this.#next ?? this.#shown;
      this.#next = undefined;
      this.#turn = 0;
      return true;
    }
    return this.#next !== undefined;
  }
}
