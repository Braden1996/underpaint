import type { Seat } from "@underpaint/design";
import { createContext, use, useMemo } from "react";

import { type Frame, type Movie, ordered, type Order, type Role, type Scene, type Subject } from "./movie.ts";
import { sceneAt, sceneOf, shotAt } from "./find.ts";
import { beside as besideOf, type Place, type Tabs } from "./places.ts";
import { type Player, type Stretch, useMoment } from "./player.ts";
import type { Reels } from "./reels.ts";

/** How much of the movie plays, and how much of it the tracks show. */
export type Scope = "movie" | "scene" | "shot";
/** The film for people, who need to see everything, or the one for a video model, with a solid for each person. */
export type Dress = "animatic" | "guide";
/** A group of tracks that can be folded into one line. */
export type Group = Role | "sounds";

/** A shot or a scene in the window over the desk. */
export interface Showing {
  place: Extract<Place, { kind: "shot" | "scene" }>;
  /** The second of a key frame to stop at. Without it the film plays from its start. */
  at?: number;
}

/** What a list of things looks like: pictures beside each other, or lines. */
export type Layout = "gallery" | "list";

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
  /** Whether spoken lines and sounds stand in words under the picture. */
  captions: boolean;
  /** Whether the orbit view goes along with the film. It stops as soon as somebody turns the view. */
  follows: boolean;
  /** Whether sounds and voices are heard. */
  loud: boolean;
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
  /** The film that plays in a window over everything else. */
  cinema: Showing | undefined;
  /** In what order people and things stand. */
  order: Order;
  /** The groups of tracks that are folded into one line. */
  folded: ReadonlySet<Group>;
  /** How the storyboard, the cards of shots, and the cards of people and things are laid out. */
  layouts: { board: Layout; shots: Layout; seen: Layout };
  /** The least width of a picture of the storyboard, in pixels. */
  least: number;
}

export interface Studio extends Open {
  movie: Movie;
  player: Player;
  reels: Reels;
  /** The page in front. */
  place: Place;
  /** Whether this is the window over the desk, and not the desk under it. */
  isAbove: boolean;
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
  /** The picture with all sides of somebody or something. */
  sheet: (drawn: { scene: string; sheet: string }, of: string) => Promise<string>;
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

/** Who and what is seen in this stretch, by what they are to the movie. */
export const usePresent = ([from, to]: Stretch): { role: Role; all: Subject[] }[] => {
  const { movie, order } = useStudio();
  return useMemo(() => {
    const there = [...movie.cast, ...movie.props].filter(({ sights }) =>
      sights.some(({ start, end }) => start < to && end > from),
    );
    return (["cast", "extra", "prop"] as const)
      .map((role) => ({
        role,
        all: ordered(
          there.filter((one) => one.role === role),
          order,
        ),
      }))
      .filter(({ all }) => all.length > 0);
  }, [movie, order, from, to]);
};

/** A page that is mostly a picture, with the tracks under it. */
export const isPicture = ({ kind }: Place): boolean => kind === "stage" || kind === "take";

/** A click that asks for a tab of its own. */
export const howOf = (event: { metaKey: boolean; ctrlKey: boolean; button: number }): "here" | "tab" =>
  event.metaKey || event.ctrlKey || event.button === 1 ? "tab" : "here";

/** Two seconds are the same picture. */
export const isAt = (time: number, other: number): boolean => Math.abs(time - other) < 0.02;

/** Goes to the key before or after. A page of a key turns to that key, and the window over the desk stays in its film. */
export const step = (studio: Studio, way: 1 | -1): void => {
  const { movie, player, place, cinema } = studio;
  const { time } = player;
  const [from, to] = cinema ? player.span(time) : [0, movie.seconds];
  const frames = movie.frames.filter(({ key }) => key.film >= from && key.film < to);
  const later = ({ key }: Frame): boolean => key.film > time + 0.01;
  const sooner = ({ key }: Frame): boolean => key.film < time - 0.01;
  const frame = way > 0 ? frames.find(later) : frames.findLast(sooner);
  if (!frame) return;
  if (place.kind === "key" && !cinema) studio.open({ kind: "key", scene: frame.scene.script, at: frame.at });
  else studio.seek(frame.key.film);
};

/** Goes to the next shot or scene, or to the one before: in the window over the desk, or on a page. */
export const turn = (studio: Studio, way: 1 | -1): void => {
  const { movie, cinema, place, show, open } = studio;
  const next = besideOf(movie, cinema?.place ?? place, way);
  if (!next) return;
  if (!cinema) open(next);
  else if (next.kind === "shot" || next.kind === "scene") show({ cinema: { place: next } });
};

/**
 * What a press on a shot, a scene or a key frame does. It plays in a window over the desk, and whoever closes that is
 * where they were. Only among the pages of the film itself, which the sidebar opens, a press goes on to the next page.
 */
export const reach = (
  studio: Studio,
  place: Extract<Place, { kind: "shot" | "scene" | "key" }>,
  event?: Parameters<typeof howOf>[0],
): void => {
  const how = event ? howOf(event) : "here";
  const isAmong = ["shot", "scene", "key"].includes(studio.place.kind) && !studio.cinema;
  if (how === "tab" || isAmong) {
    studio.open(place, how);
    return;
  }
  if (place.kind !== "key") {
    studio.show({ cinema: { place } });
    return;
  }
  const scene = sceneOf(studio.movie, place.scene);
  const key = scene?.keys.at(place.at);
  if (key) studio.show({ cinema: { place: { kind: "shot", scene: place.scene, id: key.shot }, at: key.film } });
};

/** Shows the tracks under this kind of page, or puts them away. */
export const turnDock = ({ place, dock, show }: Studio): void => {
  const kind = isPicture(place) ? "picture" : "read";
  show({ dock: { ...dock, [kind]: !dock[kind] } });
};
