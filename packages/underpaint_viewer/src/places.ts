import { sceneOf, shotOf } from "./find.ts";
import type { Movie } from "./movie.ts";

/** Everything on the desk that has a page of its own. A tab shows one of them. */
export type Place =
  | { kind: "stage" }
  | { kind: "board" }
  | { kind: "brief" }
  | { kind: "problems" }
  | { kind: "scene"; scene: string }
  | { kind: "shot"; scene: string; id: string }
  | { kind: "key"; scene: string; at: number }
  | { kind: "take"; scene: string; id: string }
  | { kind: "person"; id: string }
  | { kind: "prop"; id: string };

export interface Tab {
  id: number;
  place: Place;
  /** Where this tab was before, the last one at the end. */
  back: readonly Place[];
  /** Where it was before somebody went back, the next one at the end. */
  ahead: readonly Place[];
}

/** The tabs of the window, and which one is in front. */
export interface Tabs {
  list: readonly Tab[];
  front: number;
}

/** How many places a tab remembers. */
const MEMORY = 50;

export const FIRST: Tabs = { list: [{ id: 0, place: { kind: "stage" }, back: [], ahead: [] }], front: 0 };

/** Two places are the same page. */
export const isSame = (one: Place, other: Place): boolean =>
  one.kind === other.kind &&
  ("scene" in one && "scene" in other ? one.scene === other.scene : true) &&
  ("id" in one && "id" in other ? one.id === other.id : true) &&
  ("at" in one && "at" in other ? one.at === other.at : true);

export const frontOf = ({ list, front }: Tabs): Tab => {
  const tab = list.find(({ id }) => id === front) ?? list.at(0);
  if (!tab) throw new Error("the window has no tabs");
  return tab;
};

const withFront = (tabs: Tabs, change: (tab: Tab) => Tab): Tabs => {
  const front = frontOf(tabs);
  return { ...tabs, list: tabs.list.map((tab) => (tab === front ? change(tab) : tab)) };
};

/** Goes somewhere in the tab in front. */
export const visit = (tabs: Tabs, place: Place): Tabs =>
  withFront(tabs, (tab) =>
    isSame(tab.place, place) ? tab : { ...tab, place, back: [...tab.back, tab.place].slice(-MEMORY), ahead: [] },
  );

/** Opens a new tab at the right of the one in front. */
export const addTab = (tabs: Tabs, place: Place): Tabs => {
  const id = Math.max(...tabs.list.map((tab) => tab.id)) + 1;
  const at = tabs.list.indexOf(frontOf(tabs)) + 1;
  return { list: tabs.list.toSpliced(at, 0, { id, place, back: [], ahead: [] }), front: id };
};

/** The last tab stays. */
export const closeTab = (tabs: Tabs, id: number): Tabs => {
  const at = tabs.list.findIndex((tab) => tab.id === id);
  if (at < 0 || tabs.list.length === 1) return tabs;
  const list = tabs.list.toSpliced(at, 1);
  const front = tabs.front === id ? (list.at(Math.min(at, list.length - 1))?.id ?? 0) : tabs.front;
  return { list, front };
};

/** Puts a tab at the place of another one. */
export const moveTab = (tabs: Tabs, from: number, to: number): Tabs => {
  const tab = tabs.list.at(from);
  return tab ? { ...tabs, list: tabs.list.toSpliced(from, 1).toSpliced(to, 0, tab) } : tabs;
};

export const goBack = (tabs: Tabs): Tabs =>
  withFront(tabs, (tab) => {
    const place = tab.back.at(-1);
    return place ? { ...tab, place, back: tab.back.slice(0, -1), ahead: [...tab.ahead, tab.place] } : tab;
  });

export const goAhead = (tabs: Tabs): Tabs =>
  withFront(tabs, (tab) => {
    const place = tab.ahead.at(-1);
    return place ? { ...tab, place, ahead: tab.ahead.slice(0, -1), back: [...tab.back, tab.place] } : tab;
  });

/** The place itself, or the stage when a change to a script took it away. */
export const standing = (movie: Movie, place: Place): Place => (isThere(movie, place) ? place : { kind: "stage" });

/** Every place of the same kind, in the order of the movie: from one shot the next is one step away. */
export const alike = (movie: Movie, place: Place): Place[] => {
  switch (place.kind) {
    case "scene":
      return movie.scenes.map(({ script }) => ({ kind: "scene", scene: script }));
    case "shot":
      return movie.scenes.flatMap(({ script, shots }) => shots.map(({ id }) => ({ kind: "shot", scene: script, id })));
    case "key":
      return movie.frames.map(({ scene, at }) => ({ kind: "key", scene: scene.script, at }));
    default:
      return [];
  }
};

/** The one after this place, or before it, of the same kind. */
export const beside = (movie: Movie, place: Place, way: 1 | -1): Place | undefined => {
  const all = alike(movie, place);
  const at = all.findIndex((one) => isSame(one, place));
  return at < 0 ? undefined : all.at(at + way === -1 ? all.length : at + way);
};

const isThere = (movie: Movie, place: Place): boolean => {
  if (place.kind === "person") return movie.cast.some(({ id }) => id === place.id);
  if (place.kind === "prop") return [...movie.props, ...movie.dressing].some(({ id }) => id === place.id);
  if (!("scene" in place)) return true;
  const scene = sceneOf(movie, place.scene);
  if (place.kind === "shot") return shotOf(scene, place.id) !== undefined;
  if (place.kind === "key") return scene?.keys.at(place.at) !== undefined;
  if (place.kind === "take") return scene?.takes.some(({ name }) => name === place.id) ?? false;
  return scene !== undefined;
};
