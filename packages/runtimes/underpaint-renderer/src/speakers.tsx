import { useEffect, useState } from "react";

import { sceneAt } from "./find.ts";
import type { Movie, Scene } from "./movie.ts";
import type { Player } from "./player.ts";
import { useStudio } from "./studio.ts";
import { begin } from "./begin.ts";

/** Seconds that the sound may be away from the clock, after somebody moved it. */
const OFF = 0.12;
/** Seconds in which a sound comes and goes, so that nothing clicks. */
const SOFT = 0.012;
/** Scenes whose sound stays in memory. */
const KEPT = 6;

interface Voice {
  file: string;
  source: AudioBufferSourceNode;
  gain: GainNode;
  /** The second of the movie at which the file begins. */
  from: number;
  /** The second of the speakers at which the first second of the file would have been heard. */
  zero: number;
}

/** Plays the sound of the scene that the clock is in. While it plays the clock keeps to it. */
class Sound {
  /** It begins with the first press on play: before that a browser lets no page make a sound. */
  #context: AudioContext | undefined;
  readonly #files = new Map<string, Promise<AudioBuffer | undefined>>();
  readonly #ready = new Map<string, AudioBuffer>();
  #now: Voice | undefined;

  follow(movie: Movie, player: Player): void {
    const { time, playing, waiting } = player;
    const scene = sceneAt(movie, time);
    begin(this.#want(scene));
    if (!playing) {
      this.stop();
      return;
    }
    this.#context ??= new AudioContext();
    if (this.#context.state === "suspended") this.#context.resume().catch(() => undefined);
    const next = movie.scenes.at(scene.number);
    if (next && scene.end - time < 6) begin(this.#want(next));
    if (waiting) this.stop();
    else this.#play(scene, time - scene.start);
  }

  /** The second of the movie that is heard now. */
  readonly at = (): number | undefined => {
    if (!this.#now || this.#context?.state !== "running") return undefined;
    return this.#context.currentTime - this.#now.zero + this.#now.from;
  };

  stop(): void {
    const [context, now] = [this.#context, this.#now];
    this.#now = undefined;
    if (!context || !now) return;
    now.gain.gain.setTargetAtTime(0, context.currentTime, SOFT / 3);
    now.source.stop(context.currentTime + SOFT * 2);
  }

  #play({ sound: file, start: from }: Scene, at: number): void {
    const context = this.#context;
    const heard = file === undefined ? undefined : this.#ready.get(file);
    if (!context || file === undefined || !heard) {
      this.stop();
      return;
    }
    if (this.#now?.file === file && Math.abs(context.currentTime - this.#now.zero - at) < OFF) return;
    this.stop();
    if (at >= heard.duration) return;
    const [source, gain] = [context.createBufferSource(), context.createGain()];
    source.buffer = heard;
    gain.gain.setValueAtTime(0, context.currentTime);
    gain.gain.linearRampToValueAtTime(1, context.currentTime + SOFT);
    source.connect(gain).connect(context.destination);
    source.start(0, at);
    this.#now = { file, source, gain, from, zero: context.currentTime - at };
  }

  #want({ sound: file }: Scene): Promise<AudioBuffer | undefined> | undefined {
    if (file === undefined) return undefined;
    const known = this.#files.get(file);
    if (known) return known;
    const read = this.#read(file);
    this.#files.set(file, read);
    const oldest = [...this.#files.keys()].at(0);
    if (this.#files.size > KEPT && oldest !== undefined) {
      this.#files.delete(oldest);
      this.#ready.delete(oldest);
    }
    return read;
  }

  async #read(file: string): Promise<AudioBuffer | undefined> {
    try {
      const answer = await fetch(file);
      if (!answer.ok) return undefined;
      const heard = await new OfflineAudioContext(2, 1, 48_000).decodeAudioData(await answer.arrayBuffer());
      if (this.#files.has(file)) this.#ready.set(file, heard);
      return heard;
    } catch {
      // The film goes on without its sound, and its captions are still there.
      return undefined;
    }
  }
}

/** The sound of the movie. There is one for the whole page, however many stages stand on it. */
export const Speakers = (): undefined => {
  const { movie, player, loud } = useStudio();
  const [sound] = useState(() => new Sound());
  useEffect(() => {
    if (!loud) return undefined;
    const follow = (): void => {
      sound.follow(movie, player);
    };
    // The sound of the scene on the stage is there before somebody presses play.
    follow();
    const stop = player.watch(follow);
    player.heard = sound.at;
    return () => {
      stop();
      sound.stop();
      player.heard = () => undefined;
    };
  }, [movie, player, loud, sound]);
};
