import { Avatar, Avatars, FileIcon, Icon, Peek, Shot as Picture, Status, Text, Tip, Voice } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { type Craft, type Key, named, type Shot, short } from "./desk.ts";
import { crafts, entries, kinds, roles, things } from "./kinds.ts";
import { itemOf } from "./library.ts";
import { keysOf, sceneAt, sceneOf, shotAt, shotOf } from "./find.ts";
import { faceOf } from "./faces.ts";
import { type Character, everything, linesOf, type Scene, type Subject } from "./movie.ts";
import type { Place } from "./places.ts";
import { useMoment } from "./player.ts";
import { type State, stateOf, stateOfScene } from "./states.ts";
import { type Studio, useStudio } from "./studio.ts";

const styles = stylex.create({
  key: { display: "grid", color: color.key },
  hold: { display: "grid", placeItems: "center", flex: "none" },
  quiet: { color: color.quiet },
  still: { width: "100%", borderRadius: corner.small, marginBottom: space.s8, backgroundColor: color.well },
  words: { display: "flex", flexDirection: "column", gap: space.s4, paddingInline: space.s4, paddingBottom: space.s2 },
  voice: (hue: number) => ({ display: "inline-flex", color: `oklch(${color.personInk} ${hue})` }),
  number: { fontVariantNumeric: "tabular-nums" },
});

/** The first picture of a piece of film, and how far it is. Nothing is said of what is only staged. */
const Film = ({ src, of: { progress, share, name } }: { src: string | undefined; of: State }): ReactElement => (
  <Picture src={src} badge={progress === "waiting" ? undefined : <Status of={progress} share={share} label={name} />} />
);

const shotFilm = (scene: Scene, shot: Shot): ReactElement => (
  <Film src={scene.thumbs.at(keysOf(scene, shot.id).at(0) ?? 0)} of={stateOf(scene, shot)} />
);

const sceneFilm = (scene: Scene): ReactElement => <Film src={scene.thumbs.at(0)} of={stateOfScene(scene)} />;

const Told = ({ of: { name, means }, children }: { of: State; children: ReactElement }): ReactElement => (
  <Tip label={`${name}. ${means}`} side="right">
    <span {...stylex.props(styles.hold)}>{children}</span>
  </Tip>
);

/** How a shot begins, and how far it is. */
export const ShotMark = ({ scene, shot }: { scene: Scene; shot: Shot }): ReactElement => (
  <Told of={stateOf(scene, shot)}>{shotFilm(scene, shot)}</Told>
);

/** How a scene begins, and how far it is. */
export const SceneMark = ({ scene }: { scene: Scene }): ReactElement => (
  <Told of={stateOfScene(scene)}>{sceneFilm(scene)}</Told>
);

/** The face of somebody or the look of something, with what they are to the movie. */
export const SubjectMark = ({ of }: { of: Subject }): ReactElement => (
  <Tip label={`${of.name}. ${roles[of.role].one}`}>
    <span {...stylex.props(styles.hold)}>
      <Avatar {...faceOf(of)} />
    </span>
  </Tip>
);

/** The mark of a key frame, as on every editing desk. It is hollow when a video model needs no picture of it. */
export const KeyMark = ({ of, size = 14 }: { of?: Key; size?: number }): ReactElement => (
  <span {...stylex.props(styles.key)}>
    <Icon name={of?.paint === false ? "diamond-open" : "diamond"} size={size} />
  </span>
);

/** Why this frame is a key frame. In the colour of keys where nothing else says that it is one. */
export const KindMark = ({ of, gold = false }: { of: Key; gold?: boolean }): ReactElement => (
  <Tip label={kinds[of.kind].name}>
    <span {...stylex.props(styles.hold, gold && styles.key)}>
      <Icon name={kinds[of.kind].icon} />
    </span>
  </Tip>
);

/** Which craft this is: blocking, business, performance or dialogue. */
export const CraftMark = ({ of }: { of: Craft }): ReactElement => (
  <Tip label={`${crafts[of].name}. ${crafts[of].means}`} side="left">
    <span {...stylex.props(styles.hold, styles.quiet)}>
      <Icon name={crafts[of].icon} />
    </span>
  </Tip>
);

/** Moves beside somebody's name while they speak. */
export const Speaking = ({ of }: { of: Character }): ReactElement | undefined => {
  const { movie, player } = useStudio();
  const now = useMoment(player, (time) =>
    linesOf(shotAt(sceneAt(movie, time), time), of.name).some(({ start, end }) => time >= start && time < end),
  );
  if (!now) return undefined;
  return (
    <span {...stylex.props(styles.voice(of.hue))}>
      <Voice label={`${of.name} is speaking`} />
    </span>
  );
};

/** Some of the cast, on top of each other. */
export const Faces = ({ of, most = 5 }: { of: readonly string[]; most?: number }): ReactElement | undefined => {
  const { movie } = useStudio();
  const faces = movie.cast
    .filter(({ id }) => of.includes(id))
    .toSorted((a, b) => Number(b.role === "cast") - Number(a.role === "cast"));
  if (faces.length === 0) return undefined;
  return (
    <>
      <Avatars of={faces.slice(0, most).map(faceOf)} />
      {faces.length > most ? <Text as="span" look="time">{`+${faces.length - most}`}</Text> : undefined}
    </>
  );
};

/** The picture of a key frame and what it is for. */
export const KeyCard = ({ scene, at }: { scene: Scene; at: number }): ReactElement => {
  const key = scene.keys.at(at);
  return (
    <>
      <img src={scene.thumbs.at(at)} alt="" {...stylex.props(styles.still)} />
      <div {...stylex.props(styles.words)}>
        <Text look="strong">{key?.why}</Text>
        <Text look="note">
          {key?.paint === false ? "For the reader. A video model does well without it." : key?.fixes}
        </Text>
      </div>
    </>
  );
};

interface PeekProps {
  scene: Scene;
  at: number;
  side?: "top" | "right";
  off?: boolean;
  children: ReactElement;
}

/** The card of a key frame beside whatever stands for it, while the pointer rests there. */
export const KeyPeek = ({ scene, at, side = "top", off = false, children }: PeekProps): ReactElement => (
  <Peek side={side} off={off} delay={side === "right" ? 350 : 80} card={<KeyCard scene={scene} at={at} />}>
    {children}
  </Peek>
);

interface Described {
  name: string;
  icon: ReactElement;
  /** What it is called when something else says what kind of thing it is. */
  trail: string | undefined;
}

/** The name and the mark of anything that has a page. Tabs, menus and the search all use it. */
export const describe = ({ movie }: Pick<Studio, "movie">, place: Place): Described => {
  const own = <Icon name={things[place.kind].icon} />;
  const scene = "scene" in place ? sceneOf(movie, place.scene) : undefined;
  switch (place.kind) {
    case "scene":
      return {
        name: scene ? `${scene.number}. ${scene.name}` : place.scene,
        icon: scene ? sceneFilm(scene) : own,
        trail: short(scene?.start ?? 0),
      };
    case "shot": {
      const shot = shotOf(scene, place.id);
      return {
        name: named(place.id),
        icon: scene && shot ? shotFilm(scene, shot) : own,
        trail: short(shot?.start ?? 0),
      };
    }
    case "key": {
      const key = scene?.keys.at(place.at);
      return {
        name: key?.why ?? "",
        icon: key ? <KeyMark of={key} /> : own,
        trail: short(key?.film ?? 0),
      };
    }
    case "person":
    case "prop": {
      const subject = everything(movie).find(({ id }) => id === place.id);
      return {
        name: named(place.id),
        icon: subject ? <Avatar {...faceOf(subject)} /> : own,
        trail: subject && roles[subject.role].one,
      };
    }
    case "entry": {
      const item = itemOf(movie, place.id);
      const kind = item && entries[item.kind];
      return { name: named(place.id), icon: kind ? <Icon name={kind.icon} /> : own, trail: kind?.one };
    }
    case "take":
      return { name: place.id, icon: own, trail: scene?.name };
    case "stage":
    case "board":
    case "brief":
    case "library":
    case "problems":
      return { name: things[place.kind].name, icon: own, trail: undefined };
    default:
      throw new Error("Unknown place");
  }
};

/** The script that a scene is written in. */
export const sceneMark = (name: string): ReactElement => <FileIcon name={name} />;
