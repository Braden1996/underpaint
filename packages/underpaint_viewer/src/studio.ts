import type { Seat } from "@underpaint/design";
import { createContext, use, useMemo } from "react";

import type { Character, Frame, Movie, Scene } from "./movie.ts";
import { sceneAt, shotAt } from "./find.ts";
import type { Notes } from "./notes.ts";
import type { Place, Tabs } from "./places.ts";
import { type Player, type Stretch, useMoment } from "./player.ts";
import type { Reels } from "./reels.ts";
import { secondOf } from "./seconds.ts";

/** How much of the movie plays, and how much of it the tracks show. */
export type Scope = "movie" | "scene" | "shot";
/** People as they are, or as the solids that the guide film shows instead. */
export type Dress = "detailed" | "blobs";

/** What somebody has open and how they like it. */
export interface Open {
  tabs: Tabs;
  /** The person on the stage that somebody clicked. */
  chosen: string | undefined;
  /** Whether the stage is seen through the film camera. */
  through: boolean;
  dress: Dress;
  /** The other view over the stage, and where it sticks. */
  second: Seat & { on: boolean };
  /** Whether spoken lines stand under the picture. */
  captions: boolean;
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
  scope: Scope;
}

export interface Studio extends Open {
  movie: Movie;
  player: Player;
  reels: Reels;
  notes: Notes;
  /** The page in front. */
  place: Place;
  /** Whether a change to a script shows at once. */
  live: boolean;
  /** What is wrong with a script whose last change does not run, by its name. */
  faults: ReadonlyMap<string, string>;
  /** The whole movie in words. */
  brief: () => Promise<string>;
  show: (change: Partial<Open>) => void;
  /** Goes to a second of the movie. */
  seek: (time: number) => void;
  /** Opens a page, and brings the clock to it. */
  open: (place: Place, how?: "here" | "tab") => void;
  /** Goes to the stage at a second of the movie. */
  watch: (time: number) => void;
}

export const StudioContext = createContext<Studio | undefined>(undefined);

export const useStudio = (): Studio => {
  const studio = use(StudioContext);
  if (!studio) throw new Error("this part is outside the desk");
  return studio;
};

/** The scene that is showing. */
export const useScene = (): Scene => {
  const { movie, player } = useStudio();
  return useMoment(player, (time) => sceneAt(movie, time));
};

/** The stretch of the movie round a second. */
export const stretch = (movie: Movie, scope: Scope, time: number): Stretch => {
  if (scope === "movie") return [0, movie.seconds];
  const scene = sceneAt(movie, time);
  const { start, end } = scope === "scene" ? scene : shotAt(scene, time);
  return [start, end];
};

/** The stretch that plays now. */
export const useStretch = (): Stretch => {
  const { movie, player, scope } = useStudio();
  const from = useMoment(player, (time) => stretch(movie, scope, time)[0]);
  const to = useMoment(player, (time) => stretch(movie, scope, time)[1]);
  return [from, to];
};

/** Who has a track for this stretch: whoever is seen or speaks in it. Over many scenes the crowd is left out. */
export const usePresent = ([from, to]: Stretch): Character[] => {
  const { movie } = useStudio();
  return useMemo(() => {
    const there = movie.cast.filter(({ sights }) => sights.some(({ start, end }) => start < to && end > from));
    const billed = there.filter((person) => person.billed);
    const isLong = sceneAt(movie, from) !== sceneAt(movie, to - 0.01);
    return isLong && billed.length > 0 ? billed : there;
  }, [movie, from, to]);
};

export const STAGE = "3D stage";
export const CAMERA = "3D camera";

/** A page that is mostly a picture, with the tracks under it. */
export const isPicture = ({ kind }: Place): boolean => kind === "stage" || kind === "take";

/** A click that asks for a tab of its own. */
export const howOf = (event: { metaKey: boolean; ctrlKey: boolean; button: number }): "here" | "tab" =>
  event.metaKey || event.ctrlKey || event.button === 1 ? "tab" : "here";

/** Two seconds are the same picture. */
export const isAt = (time: number, other: number): boolean => Math.abs(time - other) < 0.02;

/** Goes to the key before or after. A page of a key turns to that key. */
export const step = (studio: Studio, way: 1 | -1): void => {
  const { movie, player, place } = studio;
  const { time } = player;
  const later = ({ key }: Frame): boolean => key.film > time + 0.01;
  const sooner = ({ key }: Frame): boolean => key.film < time - 0.01;
  const frame = way > 0 ? movie.frames.find(later) : movie.frames.findLast(sooner);
  if (!frame) return;
  if (place.kind === "key") studio.open({ kind: "key", scene: frame.scene.script, at: frame.at });
  else studio.seek(frame.key.film);
};

/** Shows the tracks under this kind of page, or puts them away. */
export const turnDock = ({ place, dock, show }: Studio): void => {
  const kind = isPicture(place) ? "picture" : "read";
  show({ dock: { ...dock, [kind]: !dock[kind] } });
};

/** Opens the page of a shot or a scene and plays it from its first second. Nothing else of the movie plays. */
export const playAlone = (studio: Studio, place: Extract<Place, { kind: "shot" | "scene" }>): void => {
  const { movie, player } = studio;
  studio.open(place);
  const start = secondOf(movie, place, -1);
  if (start !== undefined) player.seek(start);
  // The page says how much of the movie plays, and it is not there before the next picture.
  requestAnimationFrame(() => {
    if (!player.playing) player.toggle();
  });
};
