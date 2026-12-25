import {
  Avatar,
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
  Window,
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
import { Clock, Plays } from "../transport.tsx";
import { press } from "../twice.ts";
import { useNarrow } from "../width.ts";
import { Deeds } from "./facts.tsx";
import { inScenes, References, referencesOf } from "./references.tsx";
import { KeyTile, ShotTile } from "./tiles.tsx";
import { DressTool } from "./tools.tsx";

const styles = stylex.create({
  who: { display: "flex", gap: space.s12, paddingInline: space.s12, paddingBottom: space.s12 },
  names: { display: "flex", flexDirection: "column", justifyContent: "center", gap: space.s2, minWidth: 0 },
  name: { display: "flex", alignItems: "center", gap: space.s8 },
  panel: { display: "flex", flexDirection: "column", gap: space.s8 },
  view: {
    height: "max(260px, calc(100dvh - 222px))",
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: color.well,
    boxShadow: color.lift,
  },
  tools: { display: "flex", alignItems: "center" },
  side: { display: "flex", alignItems: "center", flex: "1 1 0" },
  end: { justifyContent: "flex-end" },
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

/** Somebody in the cast, or a thing. Both have the same window, in the same parts. */
export const SubjectWindow = ({ of }: { of: Subject }): ReactElement => {
  const { movie } = useStudio();
  const narrow = useNarrow();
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
  const front = there.find(({ value }) => value === tab) ?? there.at(0);
  return (
    <>
      <Window.Tabs end={front?.value === "overview" && of.sights.length > 0 ? <DressTool /> : undefined}>
        <Switcher label={`About ${of.name}`} of={there} value={front?.value ?? "overview"} onChange={turn} />
      </Window.Tabs>
      <Page.Body rail={narrow ? undefined : <SubjectRail of={of} />}>
        <Page.Column wide>
          <div role="tabpanel" {...stylex.props(styles.panel)}>
            {front?.shown}
          </div>
        </Page.Column>
      </Page.Body>
    </>
  );
};

const Overview = ({ of }: { of: Subject }): ReactElement => {
  const narrow = useNarrow();
  const [round, turn] = useState<Round>(isPerson(of) ? "there" : "alone");
  return (
    <>
      {of.sights.length > 0 ? (
        <>
          <div {...stylex.props(styles.view)}>
            <Stage look="orbit" about={of.id} alone={round === "alone"} />
          </div>
          <div {...stylex.props(styles.tools)}>
            <div {...stylex.props(styles.side)}>
              <Clock />
            </div>
            <Plays />
            <div {...stylex.props(styles.side, styles.end)}>
              <Segments label="What stands round it" of={ROUND} value={round} onChange={turn} />
            </div>
          </div>
        </>
      ) : undefined}
      {narrow ? <SubjectRail of={of} /> : undefined}
      {of.looks.length > 1 ? (
        <Page.Part title="Appearance, scene by scene">
          {of.looks.map(({ look, scenes }) => (
            <Looks key={scenes.at(0)?.script} of={look} scenes={scenes} />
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

const SubjectFacts = ({ of }: { of: Subject }): ReactElement => {
  const studio = useStudio();
  const { movie } = studio;
  const person = isPerson(of) ? of : undefined;
  const share = Math.round((of.seen / movie.seconds) * 100);
  return (
    <Properties.Root>
      <Properties.Item name="Part">
        <Chip look="bare" icon={badges[of.role].icon}>
          {roles[of.role].one}
        </Chip>
      </Properties.Item>
      <Properties.Item name="On screen">
        <Chip look="bare" icon="eye">
          <strong>{lasting(of.seen)}</strong>
        </Chip>
        <Text as="span" look="time">{`${share} % of the movie`}</Text>
      </Properties.Item>
      {person ? (
        <Properties.Item name="Speaking">
          <Chip look="bare" icon="line">
            {person.speaks > 0 ? lasting(person.speaks) : "Never"}
          </Chip>
        </Properties.Item>
      ) : undefined}
      <Properties.Item name="Scenes">
        {of.scenes.slice(0, 5).map((scene) => (
          <Chip
            key={scene.script}
            onClick={(event) => {
              press(studio, { kind: "scene", scene: scene.script }, event);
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

/** Who or what it is, and how it looks. */
const SubjectRail = ({ of }: { of: Subject }): ReactElement => {
  const look = of.looks.at(0)?.look;
  return (
    <>
      <Card.Root title="Properties">
        <div {...stylex.props(styles.who)}>
          <Avatar {...faceOf(of)} width={56} />
          <div {...stylex.props(styles.names)}>
            <div {...stylex.props(styles.name)}>
              <Text look="strong">{of.name}</Text>
              {isPerson(of) ? <Speaking of={of} /> : undefined}
            </div>
            <Text look="note" lines={5}>
              {look?.words ?? roles[of.role].one}
            </Text>
          </div>
        </div>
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
