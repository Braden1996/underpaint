// Printed from the crate `underpaint_bridge`, which says what every message is. Do not change this file.
import { type Check, either, exactly, flag, list, nullable, number, record, text } from "./shape.ts";

/** What a person wears on every window. */
export type Theme = "dark" | "light";

const isTheme: Check<Theme> = exactly("dark", "light");

/** What a page knows of its window before it draws anything. */
export interface Hello {
  /** As Rust calls it: "macos", "windows", "linux". */
  system: string;
  theme: Theme;
}

export const isHello: Check<Hello> = record({ system: text, theme: isTheme });

/** A movie that was opened before. */
export interface Movie {
  folder: string;
  /** The file of its picture. A movie whose first scene never ran has none. */
  poster: string | null;
  scenes: number;
  title: string;
}

const isMovie: Check<Movie> = record({ folder: text, poster: nullable(text), scenes: number, title: text });

/** What the first window shows. */
export interface About {
  movies: Movie[];
  /** A newer version that can be installed. */
  update: string | null;
  version: string;
}

const isAbout: Check<About> = record({ movies: list(isMovie), update: nullable(text), version: text });

export type HomeAnswer =
  | {
      about: About;
      answer: "about";
    }
  | {
      answer: "done";
    };

export const isHomeAnswer: Check<HomeAnswer> = either(
  record({ about: isAbout, answer: exactly("about") }),
  record({ answer: exactly("done") }),
);

export type OpeningAnswer =
  /** The window goes to the desk of its movie. */
  | {
      answer: "runs";
    }
  /** Its scenes are programs, and nobody said yet that they may run. */
  | {
      answer: "asks";
    }
  | {
      answer: "done";
    };

export const isOpeningAnswer: Check<OpeningAnswer> = either(
  record({ answer: exactly("runs") }),
  record({ answer: exactly("asks") }),
  record({ answer: exactly("done") }),
);

/** What the app says without being asked. */
export type Tell =
  /** The movies, or the version on offer, are others. */
  | {
      tell: "changed";
    }
  /** Whether the window has the whole screen, where its buttons are gone. */
  | {
      full: boolean;
      tell: "full";
    };

export const isTell: Check<Tell> = either(
  record({ tell: exactly("changed") }),
  record({ full: flag, tell: exactly("full") }),
);

/** What any page may say. */
export type PageAsk =
  /** It stands. The app steps in when a page never says so. */
  | {
      ask: "up";
    }
  /** Something in it broke, and it says so itself. */
  | {
      ask: "broke";
      words: string;
    }
  /** Somebody wants to try once more. The app loads the page anew, from an address that no cache knows. */
  | {
      ask: "again";
    }
  /** Somebody wants a newer version, perhaps because this one is broken. */
  | {
      ask: "update";
    };

/** What the first window may ask for. */
export type HomeAsk =
  | {
      ask: "about";
    }
  | {
      ask: "open";
      folder: string;
    }
  /** Lets the person choose a folder. */
  | {
      ask: "pick";
    }
  /** Makes a movie with a first scene. */
  | {
      ask: "create";
    }
  | {
      ask: "example";
    }
  /** Takes a movie off the list. Its folder stays as it is. */
  | {
      ask: "forget";
      folder: string;
    }
  /** Puts the words for an agent on the clipboard. */
  | {
      ask: "copyWords";
    }
  /** Installs the version that `About` offers. */
  | {
      ask: "install";
    };

/** What a window may ask for while its movie is on its way. */
export type OpeningAsk =
  /** Starts the movie of this window. `trusted` is the answer to `asks`. */
  | {
      ask: "begin";
      trusted: boolean;
    }
  /** Closes this window without its movie. */
  | {
      ask: "leave";
    };

/** What the desk of a movie may ask for. */
export type DeskAsk =
  /** Remembers the theme, and puts it on the frame of the window. */
  | {
      ask: "wear";
      theme: Theme;
    };
