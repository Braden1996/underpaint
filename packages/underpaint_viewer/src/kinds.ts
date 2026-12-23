import type { IconName } from "@underpaint/design";

import type { Kind } from "./desk.ts";

export const iconOf: Record<Kind, IconName> = {
  change: "change",
  contact: "contact",
  opening: "opening",
  answer: "line",
  line: "line",
  act: "act",
  arrival: "arrival",
};

export const nameOfKind: Record<Kind, string> = {
  change: "Something changes",
  contact: "Hands meet",
  opening: "New camera",
  answer: "The answer",
  line: "A line lands",
  act: "A gesture",
  arrival: "Somebody arrives",
};
