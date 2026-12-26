import { useSyncExternalStore } from "react";

import type { Track } from "@underpaint/block-in-stage/scene.ts";
import type { Scene } from "./movie.ts";

/** Another word for another scene: the address of its first picture changes with everything in its script. */
export const markOf = ({ script, stills }: Scene): string => `${script} ${stills.at(0) ?? ""}`;

/** The movement of each scene. It is large, so it comes when somebody is about to see it. */
export class Reels {
  readonly #read: (script: string) => Promise<Track[]>;
  readonly #here = new Map<string, { mark: string; tracks: Track[] }>();
  readonly #coming = new Set<string>();
  readonly #listeners = new Set<() => void>();

  constructor(read: (script: string) => Promise<Track[]>) {
    this.#read = read;
  }

  readonly watch = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => {
      this.#listeners.delete(listener);
    };
  };

  /** The tracks of a scene, once they are here. A change to its script makes the old ones useless. */
  of(scene: Scene): Track[] | undefined {
    const found = this.#here.get(scene.script);
    return found?.mark === markOf(scene) ? found.tracks : undefined;
  }

  async want(scene: Scene): Promise<void> {
    const mark = markOf(scene);
    if (this.of(scene) || this.#coming.has(mark)) return;
    this.#coming.add(mark);
    try {
      this.#here.set(scene.script, { mark, tracks: await this.#read(scene.script) });
      for (const listener of this.#listeners) listener();
    } catch {
      // The still of the last key frame stands there, and the next look at this scene asks again.
    } finally {
      this.#coming.delete(mark);
    }
  }
}

export const useTracks = (reels: Reels, scene: Scene): Track[] | undefined =>
  useSyncExternalStore(reels.watch, () => reels.of(scene));
