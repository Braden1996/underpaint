import { Avatar, Card, Chip, Properties, Row, Status, Text, Tile, Weight } from "@underpaint/design";
import type { ReactElement } from "react";

import { clock, type Deed, type Desk, named, type Shot } from "../desk.ts";
import { kinds, lenses } from "../kinds.ts";
import { Faces, KeyMark, KindMark, WeightMark } from "../marks.tsx";
import { About } from "../menus.tsx";
import { useMoment } from "../player.ts";
import { stateOf, weightOf } from "../states.ts";
import { howOf, useStudio } from "../studio.ts";

type Look = "list" | "bar";

/** In a card the values stand in line. Over a page they are pills. */
const chip = (look: Look): "bare" | "fill" => (look === "list" ? "bare" : "fill");

export const shotOf = (desk: Desk, id: string): Shot | undefined => desk.shots.find((shot) => shot.id === id);

export const ShotFacts = ({ shot, look = "list" }: { shot: Shot; look?: Look }): ReactElement => {
  const { desk } = useStudio();
  const plan = desk.scene.shots.find(({ id }) => id === shot.id);
  const state = stateOf(desk, shot);
  const said = [
    ["size", named(plan?.size ?? "")],
    ["lens", `${plan?.lens ?? 35} mm`],
    ["angle", plan?.path ? "" : named(plan?.angle ?? "")],
    ["side", plan?.path ? "" : named(plan?.side ?? "")],
    ["path", plan?.path ? "Its own way" : ""],
    ["operator", named(plan?.operator ?? "tripod")],
  ] as const;
  return (
    <Properties.Root look={look}>
      <Properties.Item name="Status">
        <Chip look={chip(look)} icon={<Status of={state.progress} share={state.share} />}>
          {state.name}
        </Chip>
      </Properties.Item>
      {said
        .filter(([, value]) => value !== "")
        .map(([of, value]) => (
          <Properties.Item key={of} name={lenses[of].name}>
            <Chip look={chip(look)} icon={lenses[of].icon}>
              {value}
            </Chip>
          </Properties.Item>
        ))}
      <Properties.Item name="Time">
        <Chip look={chip(look)} icon="clock">
          {`${clock(shot.start)} to ${clock(shot.end)}`}
        </Chip>
      </Properties.Item>
    </Properties.Root>
  );
};

export const KeyFacts = ({ at, look = "list" }: { at: number; look?: Look }): ReactElement | undefined => {
  const { desk, open } = useStudio();
  const key = desk.keys[at];
  const shot = key ? shotOf(desk, key.shot) : undefined;
  if (!key || !shot) return undefined;
  const state = stateOf(desk, shot);
  const weight = weightOf(key);
  return (
    <Properties.Root look={look}>
      <Properties.Item name="Reason">
        <Chip look={chip(look)} icon={kinds[key.kind].icon}>
          {kinds[key.kind].name}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Worth">
        <Chip look={chip(look)} icon={<Weight of={weight.of} />}>
          {weight.name}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Shot">
        <Chip
          look={chip(look)}
          icon={<Status of={state.progress} share={state.share} />}
          onClick={() => {
            open({ kind: "shot", id: shot.id });
          }}
        >
          {named(shot.id)}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Time">
        <Chip look={chip(look)} icon="clock">
          {clock(key.film)}
        </Chip>
      </Properties.Item>
    </Properties.Root>
  );
};

/** Some of the cast, each a way to their page. */
export const CastCard = ({ title, of }: { title: string; of: readonly string[] }): ReactElement | undefined => {
  const { people, open } = useStudio();
  const there = people.filter(({ id }) => of.includes(id));
  if (there.length === 0) return undefined;
  return (
    <Card.Root title={title}>
      <Card.Rows>
        {there.map((person) => (
          <About key={person.id} place={{ kind: "person", id: person.id }}>
            <Row.Root>
              <Row.Lead>
                <Avatar {...person} />
              </Row.Lead>
              <Row.Title
                onClick={(event) => {
                  open({ kind: "person", id: person.id }, howOf(event));
                }}
              >
                {person.name}
              </Row.Title>
            </Row.Root>
          </About>
        ))}
      </Card.Rows>
    </Card.Root>
  );
};

/** What somebody does, and when. A click goes to that second. */
export const Deeds = ({ of, whose = false }: { of: readonly Deed[]; whose?: boolean }): ReactElement => (
  <div>
    {of.map((deed) => (
      <DeedLine key={`${deed.start} ${deed.who} ${deed.does}`} deed={deed} whose={whose} />
    ))}
  </div>
);

const DeedLine = ({ deed, whose }: { deed: Deed; whose: boolean }): ReactElement => {
  const { player, people, seek } = useStudio();
  const now = useMoment(player, (time) => time >= deed.start - 0.05 && time < (deed.end ?? deed.start + 0.5));
  const person = people.find(({ name }) => name === deed.who);
  return (
    <Row.Root now={now}>
      {whose && person ? (
        <Row.Lead>
          <Avatar {...person} />
        </Row.Lead>
      ) : undefined}
      <Row.Title
        onClick={() => {
          seek(deed.start);
        }}
      >
        {named(deed.does)}
      </Row.Title>
      <Row.End>
        <Text as="span" look="time">
          {clock(deed.start)}
        </Text>
      </Row.End>
    </Row.Root>
  );
};

/** A key frame as a tile: its picture, its reason, and who is in it. */
export const KeyTile = ({ at }: { at: number }): ReactElement | undefined => {
  const { desk, player, open } = useStudio();
  const key = desk.keys[at];
  const now = useMoment(player, (time) => key !== undefined && Math.abs(time - key.film) < 0.02);
  if (!key) return undefined;
  const [wide, high] = desk.scene.picture;
  return (
    <About place={{ kind: "key", at }}>
      <Tile.Root now={now}>
        <Tile.Picture src={desk.stills[at]} shape={wide / high} />
        <Tile.Words>
          <Tile.Title
            icon={<KeyMark />}
            onClick={(event) => {
              open({ kind: "key", at }, howOf(event));
            }}
          >
            {key.why}
          </Tile.Title>
          <Tile.Foot>
            <WeightMark of={key} />
            <KindMark of={key} />
            <Faces of={key.people} />
            <Text as="span" look="time">
              {clock(key.film)}
            </Text>
          </Tile.Foot>
        </Tile.Words>
      </Tile.Root>
    </About>
  );
};

export const KeyTiles = ({ of }: { of: readonly number[] }): ReactElement => (
  <Tile.Grid least={220}>
    {of.map((at) => (
      <KeyTile key={at} at={at} />
    ))}
  </Tile.Grid>
);

/** The places of the key frames of a shot in the list of all of them. */
export const keysOf = (desk: Desk, shot: string): number[] =>
  desk.keys.flatMap((key, at) => (key.shot === shot ? [at] : []));

/** The finished films, which show every shot. */
export const TakesCard = (): ReactElement | undefined => {
  const { desk, player, open, seek } = useStudio();
  if (desk.takes.length === 0) return undefined;
  return (
    <Card.Root title="Takes">
      <Card.Rows>
        {desk.takes.map(({ name }) => (
          <About key={name} place={{ kind: "take", id: name }}>
            <Row.Root>
              <Row.Lead icon="take" />
              <Row.Title
                onClick={(event) => {
                  const { time } = player;
                  open({ kind: "take", id: name }, howOf(event));
                  seek(time);
                }}
              >
                {name}
              </Row.Title>
            </Row.Root>
          </About>
        ))}
      </Card.Rows>
    </Card.Root>
  );
};
