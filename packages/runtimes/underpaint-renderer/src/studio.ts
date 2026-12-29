import { createContext, use, useMemo } from "react";

import { sceneAt, shotAt } from "./find.ts";
import type { Choice } from "./desk.ts";
import type { Happening, Likes, Scope } from "./machine.ts";
import { type Movie, ordered, type Role, type Scene, type Subject } from "./movie.ts";
import { type Place, VIEWS, type View, type Windowed } from "./places.ts";
import { type Player, type Stretch, useMoment } from "./player.ts";
import type { Reels } from "./reels.ts";

/** What every part of the desk can ask and do. What is open is decided in `machine.ts`, and here it is only read. */
export interface Studio extends Likes {
  movie: Movie;
  player: Player;
  reels: Reels;
  /** The way in which the whole movie is seen. */
  view: View;
  /** The windows over it, the one in front at the end. */
  windows: readonly Windowed[];
  /** Where this part stands: 0 on the desk, 1 in the first window over it or in the cinema, and so on. */
  level: number;
  /** Whether the film is on the whole screen. */
  isCinema: boolean;
  /** Whether the search is open. */
  finding: boolean;
  scope: Scope;
  chosen: string | undefined;
  /** Whether a change to a script shows at once. */
  live: boolean;
  /** What is wrong with a script whose last change does not run, by its name. */
  faults: ReadonlyMap<string, string>;
  /** The whole movie in words. */
  brief: () => Promise<string>;
  /** The picture with all sides of somebody or something. */
  sheet: (drawn: { scene: string; sheet: string }, of: string) => string | Promise<string>;
  /** Changes what the guide film shows of somebody. It is not there on a page that nobody can change. */
  choose: ((choice: Choice) => Promise<void>) | undefined;
  /** Tells the desk that something has happened. */
  send: (what: Happening) => void;
  /** Changes how somebody likes the desk. */
  show: (change: Partial<Likes>) => void;
  /** Stops at a second of the movie. */
  seek: (time: number) => void;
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

/** How much plays in a window: a shot or a scene plays alone, and round a person or a thing plays their scene. */
export const scopeIn = ({ kind }: Windowed): Scope => (kind === "shot" ? "shot" : "scene");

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
  const { movie } = useStudio();
  return useMemo(() => {
    const there = [...movie.cast, ...movie.props].filter(({ sights }) =>
      sights.some(({ start, end }) => start < to && end > from),
    );
    return (["cast", "extra", "prop"] as const)
      .map((role) => ({ role, all: ordered(there.filter((one) => one.role === role)) }))
      .filter(({ all }) => all.length > 0);
  }, [movie, from, to]);
};

const isView = (place: Place): place is Extract<Place, { kind: View }> => VIEWS.some((view) => view === place.kind);

/**
 * What a press on anything does, wherever it stands. The film itself goes to the stage and plays alone there. Everything
 * else, and whatever is pressed with ⌘, opens in a window.
 */
export const reach = (
  { send }: Pick<Studio, "send">,
  place: Place,
  event?: { metaKey: boolean; ctrlKey: boolean; button: number },
): void => {
  const isAside = event !== undefined && (event.metaKey || event.ctrlKey || event.button === 1);
  if (isView(place)) send({ type: "view", view: place.kind });
  else if (place.kind === "key") send({ type: "go", place });
  else if (!isAside && (place.kind === "scene" || place.kind === "shot")) send({ type: "go", place });
  else send({ type: "open", place });
};

/** Two seconds are the same picture. */
export const isAt = (time: number, other: number): boolean => Math.abs(time - other) < 0.02;
