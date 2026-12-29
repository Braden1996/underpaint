import { sceneOf, shotOf } from "./find.ts";
import { itemOf } from "./library.ts";
import { everything, type Movie } from "./movie.ts";

/** The ways to see the whole movie. One of them is always in front. */
export const VIEWS = ["stage", "board", "brief", "library", "problems"] as const;
export type View = (typeof VIEWS)[number];

/** A piece of the film. */
export type Film =
  | { kind: "scene"; scene: string }
  | { kind: "shot"; scene: string; id: string }
  | { kind: "take"; scene: string; id: string };
/** Somebody or something in it. */
export type Being = { kind: "person"; id: string } | { kind: "prop"; id: string };
/** Somebody or something in the library, with all its versions. */
interface Kept {
  kind: "entry";
  id: string;
}
/** What opens in a window over the desk. */
export type Windowed = Film | Being | Kept;
/** What the stage can go to. */
export type Playable = Extract<Film, { kind: "scene" | "shot" }> | { kind: "key"; scene: string; at: number };

/** Everything on the desk that has a name and an icon of its own. */
export type Place = { kind: View } | Windowed | Playable;

/** Two places are the same. */
export const isSame = (one: Place, other: Place): boolean =>
  one.kind === other.kind &&
  ("scene" in one && "scene" in other ? one.scene === other.scene : true) &&
  ("id" in one && "id" in other ? one.id === other.id : true) &&
  ("at" in one && "at" in other ? one.at === other.at : true);

/** Every place of the same kind, in the order of the movie: from one shot the next is one step away. */
export const alike = (movie: Movie, place: Windowed): Windowed[] => {
  switch (place.kind) {
    case "scene":
      return movie.scenes.map(({ script }) => ({ kind: "scene", scene: script }));
    case "shot":
      return movie.scenes.flatMap(({ script, shots }) => shots.map(({ id }) => ({ kind: "shot", scene: script, id })));
    case "take":
      return [];
    case "entry": {
      const kind = itemOf(movie, place.id)?.kind;
      return (movie.library?.items ?? []).flatMap((one) => (one.kind === kind ? [{ kind: "entry", id: one.id }] : []));
    }
    case "person":
    case "prop": {
      const role = everything(movie).find(({ id }) => id === place.id)?.role;
      return everything(movie).flatMap((one) => (one.role === role ? [{ kind: place.kind, id: one.id }] : []));
    }
    default:
      throw new Error("Unknown place");
  }
};

/** The one after this place, or before it, of the same kind. */
export const beside = (movie: Movie, place: Windowed, way: 1 | -1): Windowed | undefined => {
  const all = alike(movie, place);
  const at = all.findIndex((one) => isSame(one, place));
  return at < 0 || at + way < 0 ? undefined : all.at(at + way);
};

/** Whether the movie still has it, after a change to a script. */
export const isThere = (movie: Movie, place: Windowed): boolean => {
  if (place.kind === "person" || place.kind === "prop") return everything(movie).some(({ id }) => id === place.id);
  // While the library is read again, nothing is known to be gone.
  if (place.kind === "entry") return !movie.library || itemOf(movie, place.id) !== undefined;
  const scene = sceneOf(movie, place.scene);
  if (place.kind === "shot") return shotOf(scene, place.id) !== undefined;
  if (place.kind === "take") return scene?.takes.some(({ name }) => name === place.id) ?? false;
  return scene !== undefined;
};
