import type { Face } from "@underpaint/design";

import { badges } from "./kinds.ts";
import { isPerson, type Subject } from "./movie.ts";

/** What an avatar shows of somebody or something. */
export const faceOf = (of: Subject): Face => ({
  name: of.name,
  hue: isPerson(of) ? of.hue : undefined,
  portrait: of.looks.at(0)?.drawn?.face,
  picture: of.pictures.at(0),
  badge: badges[of.role],
});
