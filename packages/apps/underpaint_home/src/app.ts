import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

/** A movie that was opened before. */
export interface Movie {
  folder: string;
  title: string;
  scenes: number;
  /** The file of its picture. A movie whose first scene never ran has none. */
  poster: string | null;
}

export interface About {
  version: string;
  movies: Movie[];
  /** A newer version that can be installed. */
  update: string | null;
}

/** Everything that this page asks of the app. The names are those of `commands.rs`. */
export const app = {
  about: (): Promise<About> => invoke("about"),
  open: (folder: string): Promise<void> => invoke("open", { folder }),
  pick: (): Promise<void> => invoke("pick"),
  create: (): Promise<void> => invoke("create"),
  example: (): Promise<void> => invoke("example"),
  forget: (folder: string): Promise<void> => invoke("forget", { folder }),
  copyWords: (): Promise<void> => invoke("copy_words"),
  update: (): Promise<void> => invoke("update"),
  /** Calls whenever the movies, or the version on offer, are others. */
  watch: (tell: () => void): Promise<() => void> => listen("movies", tell),
};
