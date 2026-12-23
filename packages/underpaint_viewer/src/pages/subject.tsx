import {
  Avatar,
  Button,
  Card,
  Chip,
  Icon,
  Page,
  Properties,
  type Segment,
  Segments,
  Status,
  Swatch,
  Text,
  Tile,
} from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { type Deed, lasting, named, type Shot } from "../desk.ts";
import type { Look as Appearance, Trait } from "../looks.ts";
import { Speaking } from "../marks.tsx";
import type { Character, Scene, Seen, Subject } from "../movie.ts";
import { Stage } from "../stage.tsx";
import { STAGE, useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { chip, Deeds, KeyTiles, type Look } from "./facts.tsx";
import { ShotTile } from "./tiles.tsx";

const styles = stylex.create({
  head: { display: "flex", alignItems: "center", gap: space.s12, paddingBottom: space.s12 },
  badge: {
    display: "grid",
    placeItems: "center",
    flex: "none",
    width: "40px",
    height: "40px",
    borderRadius: corner.row,
    color: color.body,
    backgroundColor: color.chosen,
  },
  facts: { paddingTop: space.s16 },
  view: {
    marginTop: space.s16,
    height: "340px",
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: color.well,
    boxShadow: color.lift,
  },
  tools: { display: "flex", alignItems: "center", justifyContent: "space-between", paddingTop: space.s8 },
  look: { display: "flex", flexDirection: "column", gap: space.s12, paddingBottom: space.s16 },
  portrait: {
    width: "100%",
    maxHeight: "380px",
    objectFit: "cover",
    objectPosition: "50% 5%",
    borderRadius: corner.small,
    backgroundColor: color.well,
  },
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

/** "Scene 1", or "Scenes 1, 2 and 18". */
const inScenes = (scenes: readonly Scene[]): string => {
  const numbers = scenes.map(({ number }) => String(number));
  const last = numbers.pop() ?? "";
  return numbers.length === 0 ? `Scene ${last}` : `Scenes ${numbers.join(", ")} and ${last}`;
};

const isCharacter = (of: Subject): of is Character => "speaks" in of;

/** Somebody in the cast, or a thing. Both have the same page: how they look, and every shot that they are seen in. */
export const SubjectPage = ({ of }: { of: Subject }): ReactElement => {
  const { player, watch, show } = useStudio();
  const narrow = useNarrow();
  const person = isCharacter(of) ? of : undefined;
  const [round, turn] = useState<Round>(person ? "there" : "alone");
  const shots = shotsOf(of.sights);
  const deeds = person ? shots.map((one) => ({ ...one, deeds: deedsOf(one.shot, person) })) : [];
  const words = of.looks.at(0)?.look.words;
  return (
    <Page.Column>
      <div {...stylex.props(styles.head)}>
        {person ? (
          <Avatar {...person} width={40} />
        ) : (
          <span {...stylex.props(styles.badge)}>
            <Icon name="prop" size={20} />
          </span>
        )}
        <Text as="h2" look="title">
          {of.name}
        </Text>
        {person ? <Speaking of={person} /> : undefined}
      </div>
      {words === undefined || of.looks.length > 1 ? undefined : <Text look="read">{words}</Text>}
      {narrow ? (
        <div {...stylex.props(styles.facts)}>
          <SubjectFacts of={of} look="bar" />
        </div>
      ) : undefined}
      {shots.length > 0 ? (
        <>
          <div {...stylex.props(styles.view)}>
            <Stage name={STAGE} through={false} about={of.id} alone={round === "alone"} />
          </div>
          <div {...stylex.props(styles.tools)}>
            <Segments label="What stands round it" of={ROUND} value={round} onChange={turn} />
            <Button
              icon="stage"
              small
              onClick={() => {
                watch(player.time);
                show({ through: false, chosen: person?.id });
              }}
            >
              See on the stage
            </Button>
          </div>
        </>
      ) : undefined}
      {of.looks.length > 1 || narrow ? (
        <Page.Part title="Appearance">
          {of.looks.map(({ look, scenes }) => (
            <Looks key={scenes.at(0)?.script} of={look} scenes={of.looks.length > 1 ? scenes : []} />
          ))}
        </Page.Part>
      ) : undefined}
      {shots.length > 0 ? (
        <Page.Part title={`Seen in ${shots.length} ${shots.length === 1 ? "shot" : "shots"}`}>
          <Tile.Grid least={220}>
            {shots.map(({ scene, shot }) => (
              <ShotTile key={`${scene.script} ${shot.id}`} scene={scene} shot={shot} about={of.id} />
            ))}
          </Tile.Grid>
        </Page.Part>
      ) : undefined}
      {deeds.some((one) => one.deeds.length > 0) ? (
        <Page.Part title="Action">
          {deeds.map(({ scene, shot, deeds: own }) =>
            own.length === 0 ? undefined : (
              <div key={`${scene.script} ${shot.id}`} {...stylex.props(styles.shot)}>
                <div {...stylex.props(styles.shotName)}>
                  <Text as="h3" look="strong">
                    {named(shot.id)}
                  </Text>
                  <Text as="span" look="note">
                    {`${scene.number}. ${scene.name}`}
                  </Text>
                </div>
                <Deeds of={own} />
              </div>
            ),
          )}
        </Page.Part>
      ) : undefined}
      {person ? <Frames of={person} /> : undefined}
    </Page.Column>
  );
};

const deedsOf = ({ deeds }: Shot, { name }: Character): Deed[] => deeds.filter(({ who }) => who === name);

const Frames = ({ of }: { of: Character }): ReactElement | undefined => {
  const { movie } = useStudio();
  const there = movie.scenes
    .map((scene) => ({ scene, keys: scene.keys.flatMap((key, at) => (key.people.includes(of.id) ? [at] : [])) }))
    .filter(({ keys }) => keys.length > 0);
  if (there.length === 0) return undefined;
  return (
    <Page.Part title="Key frames">
      {there.map(({ scene, keys }) => (
        <div key={scene.script} {...stylex.props(styles.shot)}>
          <KeyTiles scene={scene} of={keys} />
        </div>
      ))}
    </Page.Part>
  );
};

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
  const person = isCharacter(of) ? of : undefined;
  const share = Math.round((of.seen / movie.seconds) * 100);
  return (
    <Properties.Root look={look}>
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
      {person ? (
        <Properties.Item name="Picture">
          <Chip look={chip(look)} icon={<Status of={person.picture === undefined ? "waiting" : "done"} />}>
            {person.picture === undefined ? "Only described" : "There"}
          </Chip>
        </Properties.Item>
      ) : undefined}
    </Properties.Root>
  );
};

export const SubjectRail = ({ of }: { of: Subject }): ReactElement => {
  const look = of.looks.at(0)?.look;
  const picture = isCharacter(of) ? of.picture : undefined;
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
      {picture === undefined ? undefined : (
        <Card.Root title="Picture">
          <Card.Body>
            <img src={picture} alt={of.name} {...stylex.props(styles.portrait)} />
          </Card.Body>
        </Card.Root>
      )}
    </>
  );
};
