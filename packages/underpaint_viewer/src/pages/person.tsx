import { Avatar, Card, Chip, Page, Properties, Status, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { type Deed, type Desk, named } from "../desk.ts";
import { seenIn, stateOf } from "../states.ts";
import { useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { Deeds, KeyTiles } from "./facts.tsx";

const styles = stylex.create({
  head: { display: "flex", alignItems: "center", gap: space.s12, paddingBottom: space.s12 },
  facts: { paddingTop: space.s16 },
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

const deedsOf = (desk: Desk, shot: string, id: string): Deed[] =>
  desk.shots.find((one) => one.id === shot)?.deeds.filter(({ who }) => who === named(id)) ?? [];

/** Somebody in the cast: who they are, what they do in each shot, and the key frames that they are in. */
export const PersonPage = ({ id }: { id: string }): ReactElement | undefined => {
  const { desk, people } = useStudio();
  const narrow = useNarrow();
  const person = people.find((one) => one.id === id);
  const cast = desk.scene.cast.find((one) => one.id === id);
  if (!person || !cast) return undefined;
  const keys = desk.keys.flatMap((key, at) => (key.people.includes(id) ? [at] : []));
  return (
    <Page.Column>
      <div {...stylex.props(styles.head)}>
        <Avatar {...person} width={40} />
        <Text as="h2" look="title">
          {person.name}
        </Text>
      </div>
      <Text look="read">{cast.look}</Text>
      {narrow ? (
        <div {...stylex.props(styles.facts)}>
          <PersonFacts id={id} look="bar" />
        </div>
      ) : undefined}
      <Page.Part title="What they do">
        {desk.shots.map((shot) => {
          const deeds = deedsOf(desk, shot.id, id);
          const { progress, share } = stateOf(desk, shot);
          if (deeds.length === 0) return undefined;
          return (
            <div key={shot.id} {...stylex.props(styles.shot)}>
              <div {...stylex.props(styles.shotName)}>
                <Status of={progress} share={share} />
                <Text as="h3" look="strong">
                  {named(shot.id)}
                </Text>
              </div>
              <Deeds of={deeds} />
            </div>
          );
        })}
      </Page.Part>
      {keys.length > 0 ? (
        <Page.Part title="Key frames">
          <KeyTiles of={keys} />
        </Page.Part>
      ) : undefined}
    </Page.Column>
  );
};

const PersonFacts = ({ id, look = "list" }: { id: string; look?: "list" | "bar" }): ReactElement => {
  const { desk, open, people } = useStudio();
  const cast = desk.scene.cast.find((one) => one.id === id);
  const chip = look === "list" ? "bare" : "fill";
  const isPictured = people.find((one) => one.id === id)?.picture !== undefined;
  const shots = desk.shots.filter((shot) => seenIn(desk, shot.id).includes(id));
  return (
    <Properties.Root look={look}>
      <Properties.Item name="Status">
        <Chip look={chip} icon={<Status of={isPictured ? "done" : "waiting"} />}>
          {isPictured ? "Has a picture" : "Described"}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Height">
        <Chip look={chip} icon="height">
          {`${cast?.height.toFixed(2) ?? "?"} m`}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Shots">
        {shots.map((shot) => (
          <Chip
            key={shot.id}
            onClick={() => {
              open({ kind: "shot", id: shot.id });
            }}
          >
            {named(shot.id)}
          </Chip>
        ))}
      </Properties.Item>
    </Properties.Root>
  );
};

export const PersonRail = ({ id }: { id: string }): ReactElement => {
  const { people } = useStudio();
  const person = people.find((one) => one.id === id);
  return (
    <>
      <Card.Root title="Properties">
        <PersonFacts id={id} />
      </Card.Root>
      {person?.picture === undefined ? undefined : (
        <Card.Root title="Picture">
          <Card.Body>
            <img src={person.picture} alt={person.name} {...stylex.props(styles.portrait)} />
          </Card.Body>
        </Card.Root>
      )}
    </>
  );
};
