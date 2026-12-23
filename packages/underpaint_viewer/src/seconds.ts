import { sceneOf, shotOf } from "./find.ts";
import type { Movie } from "./movie.ts";
import type { Place } from "./places.ts";

/** The second at which something is first seen. A shot or a scene that is showing already keeps its second. */
export const secondOf = (movie: Movie, place: Place, now: number): number | undefined => {
  if (place.kind === "person" || place.kind === "prop") {
    const all = place.kind === "person" ? movie.cast : [...movie.props, ...movie.dressing];
    const sights = all.find(({ id }) => id === place.id)?.sights ?? [];
    if (sights.some(({ start, end }) => now >= start && now < end)) return undefined;
    const first = sights.at(0);
    return first && Math.min(first.end, first.start + 0.1);
  }
  if (!("scene" in place)) return undefined;
  const scene = sceneOf(movie, place.scene);
  if (place.kind === "key") return scene?.keys.at(place.at)?.film;
  const one = place.kind === "shot" ? shotOf(scene, place.id) : scene;
  return one && (now < one.start || now >= one.end) ? one.start : undefined;
};
