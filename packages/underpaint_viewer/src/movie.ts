import { hueOf } from "@underpaint/design/tint.ts";

import { type Desk, type Key, named, pictureOf, type Shot, type Sight } from "./desk.ts";
import { type Look, lookOfPerson, lookOfProp } from "./looks.ts";

/** A scene in its place in the movie. All its times are seconds of the movie. */
export interface Scene extends Desk {
  /** From 1. */
  number: number;
  name: string;
  start: number;
  end: number;
  /** What only this scene says about its look. */
  own: string;
  /** The part of that which tells it from most other scenes. */
  setting: string;
}

/** What somebody or something is to the movie. A person of the cast is described, and an extra is one of a crowd. */
export type Role = "cast" | "extra" | "prop" | "dressing";

/** One way that somebody or something looks. More than one is a change of costume. */
export interface Dressed {
  look: Look;
  scenes: Scene[];
  /** The scene whose renderer drew them like this, with a small picture of them. */
  drawn: { scene: string; face: string; sheet: string } | undefined;
}

/** Somebody or something that the movie shows. */
export interface Subject {
  id: string;
  name: string;
  role: Role;
  /** How they look, and in which scenes. */
  looks: Dressed[];
  /** The finished pictures that the scripts give, each once. */
  pictures: string[];
  scenes: Scene[];
  sights: Seen[];
  /** Seconds in the picture. */
  seen: number;
}

/** A person, with the seconds that they speak. */
export interface Character extends Subject {
  hue: number;
  speaks: number;
}

export interface Seen extends Sight {
  scene: Scene;
  shot: Shot;
}

/** A key frame, and where it is. */
export interface Frame {
  scene: Scene;
  at: number;
  key: Key;
}

export interface Movie {
  title: string;
  scenes: Scene[];
  seconds: number;
  /** What every scene says about its look. */
  look: string;
  frames: Frame[];
  cast: Character[];
  /** The things that play a part, and the things that dress the set. */
  props: Subject[];
  dressing: Subject[];
}

/** "01-inn" is called "Inn": the number is its place. */
const nameOf = (id: string): string => named(id.replace(/^\d+[-_ ]*/u, "") || id);

const parts = (look: string | undefined): string[] =>
  (look ?? "")
    .split(/[;.]\s+/u)
    .map((part) => part.replace(/\.$/u, "").trim())
    .filter((part) => part !== "");

const sentence = (words: readonly string[]): string =>
  words.map((part) => `${part.charAt(0).toUpperCase()}${part.slice(1)}.`).join(" ");

/** What the scenes say about their look: what all of them say, and what most of them say. */
interface Shared {
  common: readonly string[];
  usual: readonly string[];
}

const sharedBy = (looks: readonly string[][]): Shared => {
  const all = [...new Set(looks.flat())].map((part) => ({
    part,
    count: looks.filter((look) => look.includes(part)).length,
  }));
  if (looks.length < 2) return { common: [], usual: [] };
  return {
    common: all.flatMap(({ part, count }) => (count === looks.length ? [part] : [])),
    usual: all.flatMap(({ part, count }) => (count > looks.length / 2 ? [part] : [])),
  };
};

/** Puts a scene at its second of the movie. */
const placed = (desk: Desk, number: number, start: number, { common, usual }: Shared): Scene => {
  const later = <Timed extends { start: number; end?: number }>(one: Timed): Timed => ({
    ...one,
    start: one.start + start,
    ...(one.end === undefined ? {} : { end: one.end + start }),
  });
  const shotLater = (shot: Shot): Shot => ({
    ...later(shot),
    deeds: shot.deeds.map(later),
    sights: shot.sights.map(later),
  });
  const keyLater = (key: Key): Key => ({ ...key, film: key.film + start });
  const shots = desk.shots.map(shotLater);
  return {
    ...desk,
    number,
    name: nameOf(desk.scene.id),
    start,
    end: shots.at(-1)?.end ?? start,
    own: sentence(parts(desk.scene.look).filter((part) => !common.includes(part))),
    setting: sentence(parts(desk.scene.look).filter((part) => !usual.includes(part))),
    shots,
    keys: desk.keys.map(keyLater),
    sounds: desk.sounds.map((sound) => ({ ...later(sound), read: sound.read + start })),
  };
};

const lengthOf = (one: { start: number; end: number }): number => one.end - one.start;

export const total = (all: readonly { start: number; end: number }[]): number =>
  all.reduce((sum, one) => sum + lengthOf(one), 0);

/** What somebody says in a shot, and when. */
export const linesOf = (shot: Shot, name: string): { start: number; end: number; line: string }[] =>
  shot.deeds.flatMap(({ who, craft, line, start, end }) =>
    craft === "dialogue" && who === name
      ? [{ start, end: Math.min(shot.end, end ?? start + 1), line: line ?? "" }]
      : [],
  );

/** Collects one person or thing from all the scenes. */
const subject = (
  id: string,
  role: Role,
  scenes: readonly Scene[],
  lookIn: (scene: Scene) => Look | undefined,
): Subject => {
  const sights = scenes.flatMap((scene) =>
    scene.shots.flatMap((shot) =>
      shot.sights.flatMap(({ of, start, end }) => (of === id ? [{ of, start, end, scene, shot }] : [])),
    ),
  );
  const looks: Dressed[] = [];
  const there: Scene[] = [];
  for (const scene of scenes) {
    const look = lookIn(scene);
    if (!look) continue;
    there.push(scene);
    const same = looks.find((one) => JSON.stringify(one.look) === JSON.stringify(look));
    const portrait = scene.portraits.find(({ of }) => of === id);
    const drawn = portrait && { scene: scene.script, face: portrait.face, sheet: portrait.sheet };
    if (!same) looks.push({ look, scenes: [scene], drawn });
    else {
      same.scenes.push(scene);
      same.drawn ??= drawn;
    }
  }
  // A folder of files holds each portrait once, with the first scene that needs it.
  const first = looks.find(({ drawn }) => drawn)?.drawn;
  for (const one of looks) one.drawn ??= first;
  const pictures = scenes.flatMap((scene) => pictureOf(scene, id) ?? []);
  return {
    id,
    name: named(id),
    role,
    looks,
    pictures: [...new Set(pictures)],
    scenes: there,
    sights,
    seen: total(sights),
  };
};

const most = (one: Subject, other: Subject): number => other.seen - one.seen;

const castOf = (scenes: readonly Scene[]): Character[] => {
  const taken = new Set<number>();
  const ids = new Set(scenes.flatMap(({ scene }) => scene.cast.map(({ id }) => id)));
  const cast: Character[] = [];
  for (const [index, id] of [...ids].entries()) {
    const first = scenes.find(({ people }) => people.some((one) => one.id === id));
    const guide = hueOf(first?.people.find((one) => one.id === id)?.guide ?? [1, 1, 1]);
    // Two people of two scenes may have one colour in the guide film. On the desk each keeps their own.
    const hue = taken.has(guide) ? Math.round(index * 137.5) % 360 : guide;
    taken.add(hue);
    const own = subject(id, "cast", scenes, ({ scene, people }) => {
      const person = scene.cast.find((one) => one.id === id);
      return person && lookOfPerson(person, people.find((one) => one.id === id)?.top ?? "#999999");
    });
    const speaks = scenes.flatMap(({ shots }) => shots.flatMap((shot) => linesOf(shot, own.name)));
    cast.push({
      ...own,
      hue,
      speaks: total(speaks),
      role: own.looks.some(({ look }) => look.words !== undefined) ? "cast" : "extra",
    });
  }
  return cast.toSorted(most);
};

/** Puts the scenes together, in their order. */
export const movieOf = (title: string, desks: readonly Desk[]): Movie => {
  const shared = sharedBy(desks.map(({ scene }) => parts(scene.look)));
  const scenes: Scene[] = [];
  for (const desk of desks) scenes.push(placed(desk, scenes.length + 1, scenes.at(-1)?.end ?? 0, shared));
  const things = (role: Role, kept: (scene: Scene) => string[]): Subject[] =>
    [...new Set(scenes.flatMap(kept))]
      .map((id) =>
        subject(id, role, scenes, ({ scene }) => {
          const prop = scene.props.find((one) => one.id === id);
          return prop && lookOfProp(prop);
        }),
      )
      .toSorted(most);
  const handled = new Set(scenes.flatMap((scene) => scene.handled));
  const described = ({ scene }: Scene): string[] =>
    scene.props.flatMap(({ id, look }) => (look === undefined || handled.has(id) ? [] : [id]));
  return {
    title,
    scenes,
    seconds: scenes.at(-1)?.end ?? 0,
    look: sentence(shared.common),
    frames: scenes.flatMap((scene) => scene.keys.map((key, at) => ({ scene, at, key }))),
    cast: castOf(scenes),
    props: things("prop", (scene) => scene.handled),
    dressing: things("dressing", described),
  };
};

export const isPerson = (of: Subject): of is Character => "speaks" in of;

/** Everybody and everything, the most important first. */
export const everything = ({ cast, props, dressing }: Movie): Subject[] => [
  ...cast.filter(({ role }) => role === "cast"),
  ...cast.filter(({ role }) => role === "extra"),
  ...props,
  ...dressing,
];

/** The orders that a cast can stand in. */
export type Order = "time" | "name" | "first";

const firstOf = ({ sights }: Subject): number => sights.at(0)?.start ?? Infinity;

export const ordered = <One extends Subject>(all: readonly One[], order: Order): One[] => {
  if (order === "time") return all.toSorted(most);
  if (order === "first") return all.toSorted((one, other) => firstOf(one) - firstOf(other));
  return all.toSorted((one, other) => one.name.localeCompare(other.name, "en", { numeric: true }));
};

/** Who and what is in the picture during a shot, with the seconds, longest first. */
export const seenIn = (shot: Shot, all: readonly Subject[]): { id: string; seen: number }[] =>
  all
    .map(({ id }) => ({ id, seen: total(shot.sights.filter(({ of }) => of === id)) }))
    .filter(({ seen }) => seen > 0)
    .toSorted((one, other) => other.seen - one.seen);
