import type { IconName } from "@underpaint/design";

import type { Craft, Kind, Plan } from "./desk.ts";
import type { Place } from "./places.ts";

/** Every kind of thing on the desk has one icon and one name, wherever it stands. */
export const things: Record<Place["kind"], { icon: IconName; name: string }> = {
  stage: { icon: "stage", name: "Stage" },
  board: { icon: "board", name: "Storyboard" },
  brief: { icon: "brief", name: "Brief" },
  problems: { icon: "fault", name: "Problems" },
  scene: { icon: "scene", name: "Scene" },
  shot: { icon: "camera", name: "Shot" },
  person: { icon: "person", name: "Person" },
  prop: { icon: "prop", name: "Prop" },
  key: { icon: "diamond", name: "Key frame" },
  take: { icon: "take", name: "Take" },
};

/** What somebody does, in the words of the theatre. */
export const crafts: Record<Craft, { icon: IconName; name: string; means: string }> = {
  blocking: { icon: "blocking", name: "Blocking", means: "Where they stand, go and turn" },
  business: { icon: "contact", name: "Business", means: "What their hands do with things" },
  performance: { icon: "performance", name: "Performance", means: "Looks and gestures" },
  dialogue: { icon: "line", name: "Dialogue", means: "What they say" },
};

/** What makes a frame a key frame. */
export const kinds: Record<Kind, { icon: IconName; name: string }> = {
  change: { icon: "change", name: "Something changes" },
  contact: { icon: "contact", name: "Hands meet" },
  opening: { icon: "opening", name: "New camera" },
  answer: { icon: "line", name: "The answer" },
  line: { icon: "line", name: "A line lands" },
  act: { icon: "act", name: "A gesture" },
  arrival: { icon: "arrival", name: "Somebody arrives" },
};

type Seen = Extract<keyof Plan, "size" | "lens" | "angle" | "side" | "path" | "operator">;

/** What a script says about a camera. */
export const lenses: Record<Seen, { icon: IconName; name: string }> = {
  size: { icon: "size", name: "Size" },
  lens: { icon: "lens", name: "Lens" },
  angle: { icon: "angle", name: "Angle" },
  side: { icon: "side", name: "Side" },
  path: { icon: "path", name: "Path" },
  operator: { icon: "tripod", name: "Held by" },
};
