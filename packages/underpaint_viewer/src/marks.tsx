import { Avatar, Avatars, FileIcon, Icon, Peek, Status, Text, Tip, Voice, Weight } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { type Craft, type Key, named, type Shot, short } from "./desk.ts";
import { crafts, kinds, things } from "./kinds.ts";
import { sceneAt, sceneOf, shotAt, shotOf } from "./find.ts";
import { type Character, linesOf, type Scene } from "./movie.ts";
import type { Place } from "./places.ts";
import { useMoment } from "./player.ts";
import { type State, stateOf, stateOfScene, weightOf } from "./states.ts";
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

const StateMark = ({ of: { progress, share, name, means } }: { of: State }): ReactElement => (
  <Tip label={`${name}. ${means}`} side="right">
    <span {...stylex.props(styles.hold)}>
      <Status of={progress} share={share} label={name} />
    </span>
  </Tip>
);

/** How far a shot is. */
export const ShotMark = ({ scene, shot }: { scene: Scene; shot: Shot }): ReactElement => (
  <StateMark of={stateOf(scene, shot)} />
);

/** How far a scene is. */
export const SceneMark = ({ scene }: { scene: Scene }): ReactElement => <StateMark of={stateOfScene(scene)} />;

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
      <Icon name={crafts[of].icon} size={15} />
    </span>
  </Tip>
);

/** How much a picture of it settles. */
export const WeightMark = ({ of }: { of: Key }): ReactElement => {
  const weight = weightOf(of);
  return (
    <Tip label={`${weight.name} worth to a video model`}>
      <span {...stylex.props(styles.hold)}>
        <Weight of={weight.of} label={weight.name} />
      </span>
    </Tip>
  );
};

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
  const faces = movie.cast.filter(({ id }) => of.includes(id)).toSorted((a, b) => Number(b.billed) - Number(a.billed));
  if (faces.length === 0) return undefined;
  return (
    <>
      <Avatars of={faces.slice(0, most)} />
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

export interface Described {
  name: string;
  icon: ReactElement;
  /** What it is called when something else says what kind of thing it is. */
  trail?: string;
}

const marked = ({ progress, share, name }: State): ReactElement => <Status of={progress} share={share} label={name} />;

/** The name and the mark of anything that has a page. Tabs, menus and the search all use it. */
export const describe = ({ movie }: Pick<Studio, "movie">, place: Place): Described => {
  const own = <Icon name={things[place.kind].icon} />;
  const scene = "scene" in place ? sceneOf(movie, place.scene) : undefined;
  switch (place.kind) {
    case "scene":
      return {
        name: scene ? `${scene.number}. ${scene.name}` : place.scene,
        icon: scene ? marked(stateOfScene(scene)) : own,
        trail: short(scene?.start ?? 0),
      };
    case "shot": {
      const shot = shotOf(scene, place.id);
      return {
        name: named(place.id),
        icon: scene && shot ? marked(stateOf(scene, shot)) : own,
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
    case "person": {
      const person = movie.cast.find(({ id }) => id === place.id);
      return { name: named(place.id), icon: person ? <Avatar {...person} width={16} /> : own };
    }
    case "prop":
      return { name: named(place.id), icon: own };
    case "take":
      return { name: place.id, icon: own, ...(scene ? { trail: scene.name } : {}) };
    default:
      return { name: things[place.kind].name, icon: own };
  }
};

/** The script that a scene is written in. */
export const sceneMark = (name: string): ReactElement => <FileIcon name={name} />;
