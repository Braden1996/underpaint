import { type Face, hueOf } from "@underpaint/design";
import { createContext, use } from "react";

import { type Desk, named, pictureOf } from "./desk.ts";
import type { Notes } from "./notes.ts";
import type { Place, Tabs } from "./places.ts";
import type { Player } from "./player.ts";

/** What somebody has open and how they like it. */
export interface Open {
  tabs: Tabs;
  /** The person on the stage that somebody clicked. */
  chosen: string | undefined;
  /** Whether the stage is seen through the film camera. */
  through: boolean;
  /** Whether a take stands beside the stage. */
  beside: boolean;
  /** Whether the search is open, and where it goes. */
  finding: "here" | "tab" | undefined;
  sidebar: boolean;
  /** The cards at the right of a page. */
  rail: boolean;
  /** Whether the tracks are in sight: under a picture, and under a page to read. */
  dock: { picture: boolean; read: boolean };
  /** The tracks that are put away. */
  hidden: ReadonlySet<string>;
}

export interface Person extends Face {
  id: string;
}

export interface Studio extends Open {
  desk: Desk;
  player: Player;
  notes: Notes;
  scenes: string[];
  people: Person[];
  /** The page in front. */
  place: Place;
  /** Whether a change to the script shows at once. */
  live: boolean;
  /** What is wrong with the script, when its last change does not run. */
  fault: string | undefined;
  show: (change: Partial<Open>) => void;
  load: (scene: string) => void;
  /** Goes to a second of the film. */
  seek: (time: number) => void;
  /** Opens a page, and brings the clock to it. */
  open: (place: Place, how?: "here" | "tab") => void;
  /** Goes to the stage at a second of the film. */
  watch: (time: number) => void;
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

/** A page that is mostly a picture, with the tracks under it. */
export const isPicture = ({ kind }: Place): boolean => kind === "stage" || kind === "take";

/** A click that asks for a tab of its own. */
export const howOf = (event: { metaKey: boolean; ctrlKey: boolean; button: number }): "here" | "tab" =>
  event.metaKey || event.ctrlKey || event.button === 1 ? "tab" : "here";

/** The key before or after this second. */
export const nextKey = ({ desk, player }: Studio, way: 1 | -1): number => {
  const { time } = player;
  return way > 0
    ? desk.keys.findIndex((key) => key.film > time + 0.01)
    : desk.keys.findLastIndex((key) => key.film < time - 0.01);
};

/** Goes to the key before or after. A page of a key turns to that key. */
export const step = (studio: Studio, way: 1 | -1): void => {
  const at = nextKey(studio, way);
  const key = studio.desk.keys[at];
  if (!key) return;
  if (studio.place.kind === "key") studio.open({ kind: "key", at });
  else studio.seek(key.film);
};

/** Shows the tracks under this kind of page, or puts them away. */
export const turnDock = ({ place, dock, show }: Studio): void => {
  const kind = isPicture(place) ? "picture" : "read";
  show({ dock: { ...dock, [kind]: !dock[kind] } });
};
