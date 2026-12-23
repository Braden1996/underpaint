import { Avatar, Avatars, FileIcon, Icon, Peek, Status, Text, Tip, Weight } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { clock, type Key, named, type Shot } from "./desk.ts";
import { kinds, things } from "./kinds.ts";
import type { Place } from "./places.ts";
import { stateOf, weightOf } from "./states.ts";
import { type Studio, useStudio } from "./studio.ts";

const styles = stylex.create({
  key: { display: "grid", color: color.key },
  hold: { display: "grid", placeItems: "center", flex: "none" },
  still: { width: "100%", borderRadius: corner.small, marginBottom: space.s8 },
  words: { display: "flex", flexDirection: "column", gap: space.s4, paddingInline: space.s4, paddingBottom: space.s2 },
});

/** How far a shot is. */
export const ShotMark = ({ shot }: { shot: Shot }): ReactElement => {
  const { desk } = useStudio();
  const { progress, share, name, means } = stateOf(desk, shot);
  return (
    <Tip label={`${name}. ${means}`} side="right">
      <span {...stylex.props(styles.hold)}>
        <Status of={progress} share={share} label={name} />
      </span>
    </Tip>
  );
};

/** The mark of a key frame, as on every editing desk. */
export const KeyMark = ({ size = 14 }: { size?: number }): ReactElement => (
  <span {...stylex.props(styles.key)}>
    <Icon name="diamond" size={size} />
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

/** Some of the cast, on top of each other. */
export const Faces = ({ of }: { of: readonly string[] }): ReactElement | undefined => {
  const { people } = useStudio();
  const faces = people.filter(({ id }) => of.includes(id));
  return faces.length > 0 ? <Avatars of={faces} /> : undefined;
};

/** The still of a key frame and what it is for, beside whatever stands for it. */
export const KeyPeek = (props: { at: number; side?: "top" | "right"; children: ReactElement }): ReactElement => {
  const { desk } = useStudio();
  const key = desk.keys[props.at];
  if (!key) return props.children;
  return (
    <Peek
      side={props.side ?? "top"}
      delay={props.side === "right" ? 350 : 80}
      card={
        <>
          <img src={desk.stills[props.at]} alt="" {...stylex.props(styles.still)} />
          <div {...stylex.props(styles.words)}>
            <Text look="strong">{key.why}</Text>
            <Text look="note">{key.fixes}</Text>
          </div>
        </>
      }
    >
      {props.children}
    </Peek>
  );
};

export interface Described {
  name: string;
  icon: ReactElement;
  /** What it is called when something else says what kind of thing it is. */
  trail?: string;
}

/** The name and the mark of anything that has a page. Tabs, menus and the search all use it. */
export const describe = ({ desk, people }: Studio, place: Place): Described => {
  const own = <Icon name={things[place.kind].icon} />;
  if (place.kind === "shot") {
    const shot = desk.shots.find(({ id }) => id === place.id);
    const state = shot ? stateOf(desk, shot) : undefined;
    return {
      name: named(place.id),
      icon: state ? <Status of={state.progress} share={state.share} label={state.name} /> : own,
      trail: clock(shot?.start ?? 0),
    };
  }
  if (place.kind === "key") {
    const key = desk.keys[place.at];
    return { name: key?.why ?? "", icon: <KeyMark />, trail: clock(key?.film ?? 0) };
  }
  if (place.kind === "person") {
    const person = people.find(({ id }) => id === place.id);
    return { name: named(place.id), icon: person ? <Avatar {...person} width={16} /> : own };
  }
  if (place.kind === "take") return { name: place.id, icon: own };
  return { name: things[place.kind].name, icon: own };
};

/** The script that a scene is written in. */
export const sceneMark = (name: string): ReactElement => <FileIcon name={name} />;
