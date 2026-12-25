import { useSyncExternalStore } from "react";

/** The first and the last second of a stretch of the movie. */
export type Stretch = readonly [number, number];

/**
 * Seconds that the pictures may fall behind the sound and still catch up with it. The first picture of a scene can take
 * more than one, and nobody should hear those words twice.
 */
const LATE = 3;

/** One clock for everything on the page: the stage, the films and the timeline. */
export class Player {
  time = 0;
  playing = false;
  loop = false;
  /** The stretch of the movie that plays round a second: all of it, its scene, or its shot. */
  span: (time: number) => Stretch = () => [0, 1];
  /** How many stages stand on the page. Only for them the clock waits. */
  stages = 0;
  /** Whether the pictures of a second are not here yet. The clock waits for them. */
  waits: (time: number) => boolean = () => false;
  /** Whether it does so now. */
  waiting = false;
  /** The second that is heard now. While there is sound the pictures keep to it: a lost picture is seen less than a gap is heard. */
  heard: () => number | undefined = () => undefined;
  #end = 1;
  readonly #listeners = new Set<() => void>();
  #last = 0;
  #frame = 0;

  /** The movie has another length now. */
  load(seconds: number): void {
    this.#end = seconds;
    this.seek(this.time);
  }

  readonly watch = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => {
      this.#listeners.delete(listener);
    };
  };

  seek(time: number): void {
    this.time = Math.min(this.#end - 0.001, Math.max(0, time));
    this.#tell();
  }

  pause(): void {
    if (this.playing) this.toggle();
  }

  toggle(): void {
    const [from, to] = this.span(this.time);
    if (!this.playing && this.time > to - 0.05) this.time = from;
    this.playing = !this.playing;
    this.#last = performance.now();
    // Whoever stops and starts within one frame would leave two of them running, at twice the speed.
    cancelAnimationFrame(this.#frame);
    if (this.playing) this.#frame = requestAnimationFrame(this.#step);
    this.#tell();
  }

  repeat(on: boolean): void {
    this.loop = on;
    this.#tell();
  }

  readonly #step = (now: number): void => {
    if (!this.playing) return;
    const [from, to] = this.span(this.time);
    // The frame may have begun before the press that started the clock, and time never runs back out of a shot.
    const heard = this.heard();
    const next =
      heard !== undefined && Math.abs(heard - this.time) < LATE
        ? Math.max(this.time, heard)
        : this.time + Math.min(0.1, Math.max(0, (now - this.#last) / 1000));
    this.#last = now;
    this.waiting = false;
    if (next >= to) {
      this.time = this.loop ? from : to - 0.001;
      this.playing = this.loop;
    } else if (this.stages === 0 || !this.waits(next)) {
      this.time = next;
    } else {
      this.waiting = true;
    }
    if (this.playing) this.#frame = requestAnimationFrame(this.#step);
    this.#tell();
  };

  #tell(): void {
    for (const listener of this.#listeners) listener();
  }
}

/**
 * Something that is worked out from the clock. It draws again only when that changes, not at every frame, so it has to
 * be a plain value, or one and the same thing every time.
 */
export const useMoment = <Value>(player: Player, pick: (time: number) => Value): Value =>
  useSyncExternalStore(player.watch, () => pick(player.time));

export const useTime = (player: Player): number => useSyncExternalStore(player.watch, () => player.time);

export const usePlaying = (player: Player): boolean => useSyncExternalStore(player.watch, () => player.playing);

export const useLoop = (player: Player): boolean => useSyncExternalStore(player.watch, () => player.loop);
