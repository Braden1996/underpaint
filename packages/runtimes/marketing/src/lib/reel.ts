import { isStill, loadFilm, play } from "./films.ts";

/**
 * A film in a layer of the page, over the picture of its first frame. It shows once the browser has drawn a frame of it: a
 * phone may refuse to play a film, or take a while, and shows black until then.
 */
export class Reel {
  readonly #video: HTMLVideoElement;
  readonly #address: string;
  #loading: Promise<void> | undefined;
  #isWanted = false;

  constructor(video: HTMLVideoElement, onEnd: () => void) {
    this.#video = video;
    this.#address = video.dataset["film"] ?? "";
    video.addEventListener("ended", onEnd);
  }

  /** Gets the film, so that it can start at once later. */
  async load(): Promise<void> {
    this.#loading ??= loadFilm(this.#video, this.#address);
    return this.#loading;
  }

  /** Plays from the start. Somebody who asked for less movement keeps the picture. */
  async start(): Promise<void> {
    this.#isWanted = true;
    await this.load();
    if (this.#isWanted && !isStill()) {
      this.#video.currentTime = 0;
      this.#play();
    }
  }

  #play(): void {
    const video = this.#video;
    video.requestVideoFrameCallback(() => {
      video.dataset["seen"] = "";
    });
    play(video);
  }

  pause(): void {
    this.#isWanted = false;
    this.#video.pause();
  }

  resume(): void {
    this.#isWanted = true;
    if (!this.#video.ended && !isStill()) {
      this.#play();
    }
  }

  /** Goes back to the picture of the first frame. */
  rewind(): void {
    this.pause();
    delete this.#video.dataset["seen"];
  }
}
