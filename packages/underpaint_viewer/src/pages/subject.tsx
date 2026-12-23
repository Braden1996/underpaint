import {
  Avatar,
  Button,
  Card,
  Chip,
  Page,
  Properties,
  type Segment,
  Segments,
  Swatch,
  Switcher,
  Text,
  Tile,
  type View,
} from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { type Deed, lasting, named, type Shot } from "../desk.ts";
import { badges, roles } from "../kinds.ts";
import type { Look as Appearance, Trait } from "../looks.ts";
import { Speaking } from "../marks.tsx";
import { faceOf } from "../faces.ts";
import { isPerson, type Scene, type Seen, type Subject } from "../movie.ts";
import { Stage } from "../stage.tsx";
import { useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { chip, Deeds, type Look } from "./facts.tsx";
import { inScenes, References, referencesOf } from "./references.tsx";
import { KeyTile, ShotTile } from "./tiles.tsx";

const styles = stylex.create({
  head: { display: "flex", alignItems: "center", gap: space.s16, paddingBottom: space.s16 },
  names: { display: "flex", flexDirection: "column", gap: space.s2, minWidth: 0 },
  name: { display: "flex", alignItems: "center", gap: space.s8 },
  panel: { paddingTop: space.s16 },
  facts: { paddingTop: space.s16 },
  view: {
    height: "360px",
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: color.well,
    boxShadow: color.lift,
  },
  tools: { display: "flex", alignItems: "center", justifyContent: "space-between", paddingTop: space.s8 },
  look: { display: "flex", flexDirection: "column", gap: space.s12, paddingBottom: space.s16 },
  shot: { paddingBottom: space.s12 },
  shotName: { display: "flex", alignItems: "center", gap: space.s8, minHeight: "28px", paddingInline: space.s8 },
});

type Round = "alone" | "there";

const ROUND: readonly Segment<Round>[] = [
  { value: "alone", name: "Alone", icon: "prop", tip: "Nothing else is shown" },
  { value: "there", name: "In the scene", icon: "stage", tip: "Where it is at this second" },
];

/** Every shot that shows them, once, with where that shot is. */
const shotsOf = (sights: readonly Seen[]): { scene: Scene; shot: Shot }[] =>
  sights.filter(({ shot }, at) => sights.findIndex((one) => one.shot === shot) === at);

type Tab = "overview" | "shots" | "action" | "keys" | "references";

/** Somebody in the cast, or a thing. Both have the same page, in the same parts. */
export const SubjectPage = ({ of }: { of: Subject }): ReactElement => {
  const { movie } = useStudio();
  const [tab, turn] = useState<Tab>("overview");
  const person = isPerson(of) ? of : undefined;
  const shots = shotsOf(of.sights);
  const deeds = person
    ? shots
        .map((one) => ({ ...one, deeds: one.shot.deeds.filter(({ who }) => who === person.name) }))
        .filter((one) => one.deeds.length > 0)
    : [];
  const keys = movie.frames.filter(({ key }) => key.people.includes(of.id));
  const parts: (View<Tab> & { shown: ReactElement })[] = [
    { value: "overview", name: "Overview", shown: <Overview of={of} /> },
    {
      value: "shots",
      name: "Shots",
      count: shots.length,
      shown: (
        <Tile.Grid least={170}>
          {shots.map(({ scene, shot }) => (
            <ShotTile key={`${scene.script} ${shot.id}`} scene={scene} shot={shot} about={of.id} />
          ))}
        </Tile.Grid>
      ),
    },
    {
      value: "action",
      name: "Action",
      count: deeds.reduce((sum, one) => sum + one.deeds.length, 0),
      shown: <Action of={deeds} />,
    },
    {
      value: "keys",
      name: "Key frames",
      count: keys.length,
      shown: (
        <Tile.Grid least={170}>
          {keys.map(({ scene, at }) => (
            <KeyTile key={`${scene.script} ${at}`} scene={scene} at={at} />
          ))}
        </Tile.Grid>
      ),
    },
    { value: "references", name: "References", count: referencesOf(of), shown: <References of={of} /> },
  ];
  const there = parts.filter(({ count }) => count !== 0);
  return (
    <Page.Column>
      <div {...stylex.props(styles.head)}>
        <Avatar {...faceOf(of)} width={56} />
        <div {...stylex.props(styles.names)}>
          <div {...stylex.props(styles.name)}>
            <Text as="h2" look="title">
              {of.name}
            </Text>
            {person ? <Speaking of={person} /> : undefined}
          </div>
          <Text look="note">{roles[of.role].one}</Text>
        </div>
      </div>
      <Switcher label="Parts of this page" of={there} value={tab} onChange={turn} />
      <div role="tabpanel" {...stylex.props(styles.panel)}>
        {(there.find(({ value }) => value === tab) ?? parts.at(0))?.shown}
      </div>
    </Page.Column>
  );
};

const Overview = ({ of }: { of: Subject }): ReactElement => {
  const { player, watch, show } = useStudio();
  const narrow = useNarrow();
  const [round, turn] = useState<Round>(isPerson(of) ? "there" : "alone");
  const words = of.looks.at(0)?.look.words;
  return (
    <>
      {of.sights.length > 0 ? (
        <>
          <div {...stylex.props(styles.view)}>
            <Stage through={false} about={of.id} alone={round === "alone"} />
          </div>
          <div {...stylex.props(styles.tools)}>
            <Segments label="What stands round it" of={ROUND} value={round} onChange={turn} />
            <Button
              icon="stage"
              small
              onClick={() => {
                watch(player.time);
                show({ through: false, chosen: isPerson(of) ? of.id : undefined });
              }}
            >
              See on the stage
            </Button>
          </div>
        </>
      ) : undefined}
      {narrow ? (
        <div {...stylex.props(styles.facts)}>
          <SubjectFacts of={of} look="bar" />
        </div>
      ) : undefined}
      {words === undefined || of.looks.length > 1 ? undefined : (
        <Page.Part title="In words">
          <Text look="read">{words}</Text>
        </Page.Part>
      )}
      {of.looks.length > 1 || narrow ? (
        <Page.Part title="Appearance">
          {of.looks.map(({ look, scenes }) => (
            <Looks key={scenes.at(0)?.script} of={look} scenes={of.looks.length > 1 ? scenes : []} />
          ))}
        </Page.Part>
      ) : undefined}
    </>
  );
};

/** Everything that somebody does, shot by shot. */
const Action = ({ of }: { of: readonly { scene: Scene; shot: Shot; deeds: Deed[] }[] }): ReactElement => (
  <>
    {of.map(({ scene, shot, deeds }) => (
      <div key={`${scene.script} ${shot.id}`} {...stylex.props(styles.shot)}>
        <div {...stylex.props(styles.shotName)}>
          <Text as="h3" look="strong">
            {named(shot.id)}
          </Text>
          <Text as="span" look="note">
            {`${scene.number}. ${scene.name}`}
          </Text>
        </div>
        <Deeds of={deeds} />
      </div>
    ))}
  </>
);

/** How a person or a thing looks: in words, by its form, and by its colours. A change of costume is a second one. */
const Looks = ({ of, scenes }: { of: Appearance; scenes: readonly Scene[] }): ReactElement => (
  <div {...stylex.props(styles.look)}>
    {scenes.length > 0 ? (
      <>
        <Text look="note">{inScenes(scenes)}</Text>
        {of.words === undefined ? undefined : <Text>{of.words}</Text>}
      </>
    ) : undefined}
    <Properties.Root look="bar">
      {of.form.map((trait) => (
        <TraitItem key={trait.name} of={trait} />
      ))}
      {of.colours.map((trait) => (
        <TraitItem key={trait.name} of={trait} />
      ))}
    </Properties.Root>
  </div>
);

const TraitItem = ({ of: { name, value, colour, shines = false } }: { of: Trait }): ReactElement => (
  <Properties.Item name={name}>
    <Chip {...(colour === undefined ? {} : { icon: <Swatch colour={colour} shines={shines} /> })}>
      {value ?? colour}
    </Chip>
  </Properties.Item>
);

const SubjectFacts = ({ of, look = "list" }: { of: Subject; look?: Look }): ReactElement => {
  const { movie, open } = useStudio();
  const person = isPerson(of) ? of : undefined;
  const share = Math.round((of.seen / movie.seconds) * 100);
  return (
    <Properties.Root look={look}>
      <Properties.Item name="Part">
        <Chip look={chip(look)} icon={badges[of.role].icon}>
          {roles[of.role].one}
        </Chip>
      </Properties.Item>
      <Properties.Item name="On screen">
        <Chip look={chip(look)} icon="eye">
          <strong>{lasting(of.seen)}</strong>
        </Chip>
        <Text as="span" look="time">{`${share} % of the movie`}</Text>
      </Properties.Item>
      {person ? (
        <Properties.Item name="Speaking">
          <Chip look={chip(look)} icon="line">
            {person.speaks > 0 ? lasting(person.speaks) : "Never"}
          </Chip>
        </Properties.Item>
      ) : undefined}
      <Properties.Item name="Scenes">
        {of.scenes.slice(0, 5).map((scene) => (
          <Chip
            key={scene.script}
            onClick={() => {
              open({ kind: "scene", scene: scene.script });
            }}
          >
            {String(scene.number)}
          </Chip>
        ))}
        {of.scenes.length > 5 ? <Text as="span" look="time">{`+${of.scenes.length - 5}`}</Text> : undefined}
      </Properties.Item>
    </Properties.Root>
  );
};

export const SubjectRail = ({ of }: { of: Subject }): ReactElement => {
  const look = of.looks.at(0)?.look;
  return (
    <>
      <Card.Root title="Properties">
        <SubjectFacts of={of} />
      </Card.Root>
      {look && of.looks.length === 1 ? (
        <Card.Root title="Appearance">
          <Properties.Root>
            {[...look.form, ...look.colours].map(({ name, value, colour, shines = false }) => (
              <Properties.Item key={name} name={name}>
                <Chip
                  look="bare"
                  {...(colour === undefined ? {} : { icon: <Swatch colour={colour} shines={shines} /> })}
                >
                  {value ?? colour}
                </Chip>
              </Properties.Item>
            ))}
          </Properties.Root>
        </Card.Root>
      ) : undefined}
    </>
  );
};
