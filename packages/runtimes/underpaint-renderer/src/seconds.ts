import { sceneOf, shotOf } from "./find.ts";
import { everything, type Movie } from "./movie.ts";
import type { Playable, Windowed } from "./places.ts";

/**
 * Where the clock has to go to show something, or nothing when it is showing already. A scene or a shot that is asked for
 * afresh begins at its start.
 */
export const secondOf = (movie: Movie, place: Playable | Windowed, now: number, fresh = false): number | undefined => {
  if (place.kind === "person" || place.kind === "prop") {
    const sights = everything(movie).find(({ id }) => id === place.id)?.sights ?? [];
    if (sights.some(({ start, end }) => now >= start && now < end)) return undefined;
    const first = sights.at(0);
    return first && Math.min(first.end, first.start + 0.1);
  }
  if (place.kind === "entry") return undefined;
  const scene = sceneOf(movie, place.scene);
  if (place.kind === "key") return scene?.keys.at(place.at)?.film;
  const one = place.kind === "shot" ? shotOf(scene, place.id) : scene;
  return one && (fresh || now < one.start || now >= one.end) ? one.start : undefined;
};
