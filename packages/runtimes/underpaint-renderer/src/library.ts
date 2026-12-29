import type { Movie, Scene } from "./movie.ts";

/** What something in the library is. */
export type EntryKind = "character" | "extras" | "prop" | "set";
/** The one job of a picture. */
export type Shows = "face" | "whole" | "back" | "detail" | "place" | "sky" | "frame";

export interface Reference {
  file: string;
  shows: Shows;
  /** Whether it goes to the video model. The others are tries. */
  chosen?: boolean;
  note?: string;
  made?: { with?: string; prompt?: string; from?: string[]; cost?: string };
}

export interface Style {
  medium?: string;
  lens?: string;
  light?: string;
  colour?: string;
  texture?: string;
  avoid?: string;
  pictures?: Reference[];
}

interface Setting {
  place?: string;
  hour?: string;
  weather?: string;
  sky?: string;
  pictures?: Reference[];
}

/** Where and when a scene happens. */
interface Where {
  scene: string;
  sequence?: string;
  setting: Setting;
  /** Only when it is another one than that of the movie. */
  style?: Style;
}

/** One version of something: an outfit, a state, an hour. */
export interface Way {
  version?: string;
  look?: string;
  pictures: Reference[];
  /** The pictures that the scenes ask for and that nobody has chosen yet. */
  missing: Shows[];
  seconds: number;
  /** What the scenes call it. */
  names: { scene: string; id: string }[];
}

/** Somebody or something that the movie shows. */
export interface Item {
  id: string;
  kind: EntryKind;
  /** Without this, only the scenes know it. */
  known: boolean;
  described: boolean;
  look?: string;
  keep: string[];
  avoid: string[];
  /** The pictures that hold for every version. */
  pictures: Reference[];
  ways: Way[];
}

export interface Library {
  style: Style;
  places: Where[];
  items: Item[];
  faults: { rule: string; who: string; message: string; fix: string }[];
}

const under = (pictures: readonly Reference[] | undefined, folder: string): Reference[] => {
  const moved = (picture: Reference): Reference => ({ ...picture, file: folder + picture.file });
  return (pictures ?? []).map(moved);
};

/** The library with every file as the page finds it. */
export const reached = (library: Library, folder: string): Library => {
  const styled = (style: Style): Style => ({ ...style, pictures: under(style.pictures, folder) });
  const placed = (where: Where): Where => {
    const { setting, style } = where;
    const next: Where = { ...where, setting: { ...setting, pictures: under(setting.pictures, folder) } };
    if (style) next.style = styled(style);
    return next;
  };
  const way = (one: Way): Way => ({ ...one, pictures: under(one.pictures, folder) });
  const item = (one: Item): Item => ({ ...one, pictures: under(one.pictures, folder), ways: one.ways.map(way) });
  return {
    ...library,
    style: styled(library.style),
    places: library.places.map(placed),
    items: library.items.map(item),
  };
};

export const itemOf = ({ library }: Pick<Movie, "library">, id: string): Item | undefined =>
  library?.items.find((item) => item.id === id);

/** How many pictures are still missing. */
export const missingIn = ({ ways }: Item): number => ways.reduce((sum, { missing }) => sum + missing.length, 0);

const FIRST: readonly Shows[] = ["place", "whole", "face", "detail", "back", "sky", "frame"];

/** The picture that stands for it: a chosen one if there is one, and the one that shows most of it. */
export const coverOf = ({ pictures, ways }: Item): Reference | undefined => {
  const all = [...ways.flatMap((way) => way.pictures), ...pictures];
  const best = (some: readonly Reference[]): Reference | undefined =>
    some.toSorted((one, other) => FIRST.indexOf(one.shows) - FIRST.indexOf(other.shows)).at(0);
  return best(all.filter(({ chosen }) => chosen === true)) ?? best(all);
};

/** Where the renderer has drawn it: the scene and its name there. A set is drawn as the first picture of its scene. */
export const drawnIn = (movie: Movie, ways: readonly Way[]): { scene: Scene; id: string } | undefined => {
  const names = ways.flatMap((way) => way.names);
  const found = names.map(({ scene, id }) => ({ scene: movie.scenes.find(({ script }) => script === scene), id }));
  for (const { scene, id } of found) if (scene) return { scene, id };
  return undefined;
};

/** What a setting says, one line for each part that it names. */
export const wordsOf = ({ place, hour, weather, sky }: Setting): { name: string; value: string }[] =>
  [
    { name: "Place", value: place },
    { name: "Hour", value: hour },
    { name: "Weather", value: weather },
    { name: "Sky", value: sky },
  ].flatMap(({ name, value }) => (value === undefined ? [] : [{ name, value }]));

/** What a style says, one line for each part that it names. */
export const saidBy = ({ medium, lens, light, colour, texture, avoid }: Style): { name: string; value: string }[] =>
  [
    { name: "Medium", value: medium },
    { name: "Lens", value: lens },
    { name: "Light", value: light },
    { name: "Colour", value: colour },
    { name: "Texture", value: texture },
    { name: "Never", value: avoid },
  ].flatMap(({ name, value }) => (value === undefined ? [] : [{ name, value }]));

/** Scenes after each other that share all of their setting stand together. */
export const stretches = (places: readonly Where[]): (Where & { scenes: string[] })[] => {
  const all: (Where & { scenes: string[] })[] = [];
  for (const where of places) {
    const last = all.at(-1);
    const same = (one: Where): string => JSON.stringify([one.sequence, one.setting, one.style]);
    if (last && same(last) === same(where)) last.scenes.push(where.scene);
    else all.push({ ...where, scenes: [where.scene] });
  }
  return all.filter(
    ({ setting, style }) => wordsOf(setting).length > 0 || (setting.pictures ?? []).length > 0 || Boolean(style),
  );
};
