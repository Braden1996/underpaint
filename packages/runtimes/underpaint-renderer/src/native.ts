import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { ThemeName } from "@underpaint/design";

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

/** Everything that a page asks of the native side. The names are those of `commands.rs`. */
export const app = {
  /**
   * Starts the movie of this window. When it runs, the window goes to its desk. It asks first when the scenes are programs from
   * somebody new, and starts them only after `trusted`.
   */
  begin: (trusted: boolean): Promise<"runs" | "asks"> => invoke("begin", { trusted }),
  /** Closes this window without its movie. */
  leave: (): Promise<void> => invoke("leave"),
  about: (): Promise<About> => invoke("about"),
  open: (folder: string): Promise<void> => invoke("open", { folder }),
  pick: (): Promise<void> => invoke("pick"),
  create: (): Promise<void> => invoke("create"),
  example: (): Promise<void> => invoke("example"),
  forget: (folder: string): Promise<void> => invoke("forget", { folder }),
  copyWords: (): Promise<void> => invoke("copy_words"),
  update: (): Promise<void> => invoke("update"),
  wear: (theme: ThemeName): Promise<void> => invoke("wear", { theme }),
  /** Calls whenever the movies, or the version on offer, are others. */
  watch: (tell: () => void): Promise<() => void> => listen("movies", tell),
};
