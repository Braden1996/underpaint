import { useSyncExternalStore } from "react";

/** One clock for everything on the page: the stage, the films and the timeline. */
export class Player {
  seconds: number;
  time = 0;
  playing = false;
  readonly #listeners = new Set<() => void>();
  #last = 0;

  constructor(seconds: number) {
    this.seconds = seconds;
  }

  /** The scene has another length now. */
  load(seconds: number): void {
    this.seconds = seconds;
    this.seek(this.time);
  }

  readonly watch = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => this.#listeners.delete(listener);
  };

  seek(time: number): void {
    this.time = Math.min(this.seconds - 0.001, Math.max(0, time));
    this.#tell();
  }

  pause(): void {
    if (this.playing) this.toggle();
  }

  toggle(): void {
    if (this.time > this.seconds - 0.05) this.time = 0;
    this.playing = !this.playing;
    this.#last = performance.now();
    if (this.playing) requestAnimationFrame(this.#step);
    this.#tell();
  }

  readonly #step = (now: number): void => {
    if (!this.playing) return;
    this.time += Math.min(0.1, (now - this.#last) / 1000);
    this.#last = now;
    if (this.time >= this.seconds) {
      this.time = this.seconds - 0.001;
      this.playing = false;
    } else {
      requestAnimationFrame(this.#step);
    }
    this.#tell();
  };

  #tell(): void {
    for (const listener of this.#listeners) listener();
  }
}

/**
 * Something that is worked out from the clock. It draws again only when that changes, not at every frame, so it has to
 * be a plain value.
 */
export const useMoment = <Value extends string | number | boolean | undefined>(
  player: Player,
  pick: (time: number) => Value,
): Value => useSyncExternalStore(player.watch, () => pick(player.time));

export const useTime = (player: Player): number => useSyncExternalStore(player.watch, () => player.time);

export const usePlaying = (player: Player): boolean => useSyncExternalStore(player.watch, () => player.playing);
