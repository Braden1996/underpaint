import type { Entry, Kind, Movie, Reference, Sequence, Shows } from "./schema.ts";

/** Everything about an entry but its name and what it is. */
type About<Versions extends string> = Omit<Entry, "id" | "kind" | "versions"> & {
  versions?: Record<Versions, NonNullable<Entry["versions"]>[string]>;
};

/** Somebody or something in the library. A scene takes it with `as`. */
export type Kept<Versions extends string = string> = Entry & {
  /** In one of its versions, or without one: `actor("ada", { ...ada.as("shop"), height: 1.7, at: [0, 1], facing: 0 })`. */
  as: (version?: Versions) => { is: string };
};

function kept<Versions extends string>(kind: Kind, id: string, about: About<Versions>): Kept<Versions> {
  return { id, kind, ...about, as: (version) => ({ is: version === undefined ? id : `${id}/${version}` }) };
}

/** Somebody whom the viewer has to know again. The versions are outfits and ages. */
export function character<Versions extends string = never>(id: string, about: About<Versions>): Kept<Versions> {
  return kept("character", id, about);
}

/** People whom nobody has to know again: a crowd, the guests, the guards. The versions are different faces and clothes. */
export function extras<Versions extends string = never>(id: string, about: About<Versions>): Kept<Versions> {
  return kept("extras", id, about);
}

/** A thing. The versions are its states: sealed, opened, burnt. `prop` puts it on a stage. */
export function thing<Versions extends string = never>(id: string, about: About<Versions>): Kept<Versions> {
  return kept("prop", id, about);
}

/** A place with everything in it. The versions are hours and weather. A scene names it as its `place`. */
export function set<Versions extends string = never>(id: string, about: About<Versions>): Kept<Versions> {
  return kept("set", id, about);
}

type More = Pick<Reference, "note" | "made">;

/** A picture that goes to the video model. */
export function chosen(file: string, shows: Shows, more: More = {}): Reference {
  return { file, shows, chosen: true, ...more };
}

/** A picture that nobody has chosen yet. */
export function tried(file: string, shows: Shows, more: More = {}): Reference {
  return { file, shows, ...more };
}

/** Scenes that share a setting, in the order of the movie. */
export function sequence(id: string, about: Omit<Sequence, "id">): Sequence {
  return { id, ...about };
}

/** The movie, as the file `movie.ts` exports it. */
export function movie(about: Movie): Movie {
  return about;
}
