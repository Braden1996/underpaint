import type { Film } from "./film.ts";
import type { Layer, OwnLayer } from "./layers.ts";

/** Everything that lies over one film. The later one of two layers lies on top. */
export interface Overlay<Own extends OwnLayer = OwnLayer> {
  readonly film: Film;
  readonly layers: readonly (Layer | Own)[];
}

/** Writes an overlay. A file exports one as its default, and `overpaint check`, `still` and `render` read it. */
export const overlay = <Own extends OwnLayer = OwnLayer>(
  film: Film,
  ...layers: readonly (Layer | Own)[]
): Overlay<Own> => ({
  film,
  layers,
});
