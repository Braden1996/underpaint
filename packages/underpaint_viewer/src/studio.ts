import { hueOf } from "@underpaint/design";
import { createContext, use } from "react";

import { type Desk, named, pictureOf } from "./desk.ts";
import type { Notes } from "./notes.ts";
import type { Player } from "./player.ts";

/** What the side panel tells about. Without one it follows the shot that is playing. */
export type Choice =
  | { kind: "scene" }
  | { kind: "person"; id: string }
  | { kind: "key"; at: number }
  | { kind: "shot"; id: string };

export type View = "stage" | "board";

/** What a person has open. */
export interface Open {
  view: View;
  choice: Choice | undefined;
  /** Whether the stage is seen through the film camera. */
  through: boolean;
  /** The take beside the stage. */
  take: string | undefined;
  finding: boolean;
}

export interface Person {
  id: string;
  name: string;
  hue: number;
  picture: string | undefined;
}

export interface Studio extends Open {
  desk: Desk;
  player: Player;
  notes: Notes;
  scenes: string[];
  people: Person[];
  /** What is wrong with the script, when its last change does not run. */
  fault: string | undefined;
  show: (change: Partial<Open>) => void;
  load: (scene: string) => void;
  /** Goes to a second of the film, and tells about this. */
  go: (time: number, choice?: Choice) => void;
}

export const peopleOf = (desk: Desk): Person[] =>
  desk.people.map(({ id, guide }) => ({ id, name: named(id), hue: hueOf(guide), picture: pictureOf(desk, id) }));

export const StudioContext = createContext<Studio | undefined>(undefined);

export const useStudio = (): Studio => {
  const studio = use(StudioContext);
  if (!studio) throw new Error("this part is outside the desk");
  return studio;
};

export const STAGE = "3D stage";
export const CAMERA = "3D camera";

/** The key before or after this second. */
export const nextKey = ({ desk, player }: Studio, way: 1 | -1): number => {
  const { time } = player;
  return way > 0
    ? desk.keys.findIndex((key) => key.film > time + 0.01)
    : desk.keys.findLastIndex((key) => key.film < time - 0.01);
};
