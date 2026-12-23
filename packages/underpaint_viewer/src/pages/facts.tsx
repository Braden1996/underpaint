import { Avatar, Card, Chip, Icon, IconButton, Properties, Row, Status, Text, Tile, Weight } from "@underpaint/design";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { clock, type Deed, lasting, named, type Shot } from "../desk.ts";
import { kinds, lenses } from "../kinds.ts";
import { CraftMark, Faces, KeyMark, KindMark, Speaking, WeightMark } from "../marks.tsx";
import { About } from "../menus.tsx";
import { shotOf } from "../find.ts";
import { type Character, linesOf, type Scene, seenIn, type Subject, total } from "../movie.ts";
import { useMoment } from "../player.ts";
import { stateOf, weightOf } from "../states.ts";
import { howOf, isAt, useStudio } from "../studio.ts";

export type Look = "list" | "bar";

/** In a card the values stand in line. Over a page they are pills. */
export const chip = (look: Look): "bare" | "fill" => (look === "list" ? "bare" : "fill");

export const ShotFacts = (props: { scene: Scene; shot: Shot; look?: Look }): ReactElement => {
  const { scene, shot, look = "list" } = props;
  const plan = scene.scene.shots.find(({ id }) => id === shot.id);
  const state = stateOf(scene, shot);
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
      <Properties.Item name="Duration">
        <Chip look={chip(look)} icon="clock">
          <strong>{lasting(shot.end - shot.start)}</strong>
        </Chip>
        <Text as="span" look="time">{`from ${clock(shot.start)}`}</Text>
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
      <Properties.Item name="Status">
        <Chip look={chip(look)} icon={<Status of={state.progress} share={state.share} />}>
          {state.name}
        </Chip>
      </Properties.Item>
    </Properties.Root>
  );
};

export const KeyFacts = (props: { scene: Scene; at: number; look?: Look }): ReactElement | undefined => {
  const { scene, at, look = "list" } = props;
  const { open } = useStudio();
  const key = scene.keys.at(at);
  const shot = key && shotOf(scene, key.shot);
  if (!shot) return undefined;
  const state = stateOf(scene, shot);
  const weight = weightOf(key);
  return (
    <Properties.Root look={look}>
      <Properties.Item name="Time">
        <Chip look={chip(look)} icon="clock">
          {clock(key.film)}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Reason">
        <Chip look={chip(look)} icon={kinds[key.kind].icon}>
          {kinds[key.kind].name}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Used for">
        <Chip look={chip(look)} icon={<KeyMark of={key} />}>
          {key.paint ? "Video model and reader" : "Reader only"}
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
            open({ kind: "shot", scene: scene.script, id: shot.id });
          }}
        >
          {named(shot.id)}
        </Chip>
      </Properties.Item>
    </Properties.Root>
  );
};

/** How long somebody is seen, and how long they speak. */
const PersonLine = ({ of, seen, speaks }: { of: Character; seen: number; speaks: number }): ReactElement => {
  const { open } = useStudio();
  const place = { kind: "person", id: of.id } as const;
  return (
    <About place={place}>
      <Row.Root>
        <Row.Lead>
          <Avatar {...of} />
        </Row.Lead>
        <Row.Title
          onClick={(event) => {
            open(place, howOf(event));
          }}
        >
          {of.name}
        </Row.Title>
        <Speaking of={of} />
        <Row.End>
          {speaks > 0 ? <Measure icon="line" of={speaks} label="speaking" /> : undefined}
          <Measure icon="eye" of={seen} label="in the picture" />
        </Row.End>
      </Row.Root>
    </About>
  );
};

const measure = stylex.create({
  root: { display: "inline-flex", alignItems: "center", gap: "3px" },
});

const Measure = (props: { icon: "eye" | "line"; of: number; label: string }): ReactElement => (
  <span title={`${lasting(props.of)} ${props.label}`} {...stylex.props(measure.root)}>
    <Icon name={props.icon} size={12} />
    {lasting(props.of)}
  </span>
);

/** Who is in these shots, with the seconds that they are seen and speak. */
export const PeopleCard = ({ title, of }: { title: string; of: readonly Shot[] }): ReactElement | undefined => {
  const { movie } = useStudio();
  const all = movie.cast
    .map((person) => ({
      person,
      seen: of.reduce((sum, shot) => sum + total(shot.sights.filter((sight) => sight.of === person.id)), 0),
      speaks: of.reduce((sum, shot) => sum + total(linesOf(shot, person.name)), 0),
    }))
    .filter(({ seen, speaks }) => seen + speaks > 0)
    .toSorted((a, b) => Number(b.person.billed) - Number(a.person.billed) || b.seen - a.seen);
  if (all.length === 0) return undefined;
  return (
    <Card.Root title={title}>
      <Card.Rows>
        {all.map(({ person, seen, speaks }) => (
          <PersonLine key={person.id} of={person} seen={seen} speaks={speaks} />
        ))}
      </Card.Rows>
    </Card.Root>
  );
};

/** Things, each a way to its page. */
export const PropsCard = (props: {
  title: string;
  shots: readonly Shot[];
  of: readonly Subject[];
}): ReactElement | undefined => {
  const { title, shots, of } = props;
  const { open } = useStudio();
  const seen = new Map<string, number>();
  for (const shot of shots) for (const one of seenIn(shot, of)) seen.set(one.id, (seen.get(one.id) ?? 0) + one.seen);
  const there = of.filter(({ id }) => seen.has(id));
  if (there.length === 0) return undefined;
  return (
    <Card.Root title={title}>
      <Card.Rows>
        {there.map(({ id, name }) => (
          <About key={id} place={{ kind: "prop", id }}>
            <Row.Root>
              <Row.Lead icon="prop" />
              <Row.Title
                onClick={(event) => {
                  open({ kind: "prop", id }, howOf(event));
                }}
              >
                {name}
              </Row.Title>
              <Row.End>
                <Measure icon="eye" of={seen.get(id) ?? 0} label="in the picture" />
              </Row.End>
            </Row.Root>
          </About>
        ))}
      </Card.Rows>
    </Card.Root>
  );
};

/** The shots of a scene with their pictures. A press goes to the first second of one, and the arrow opens its page. */
export const ShotsCard = ({ scene }: { scene: Scene }): ReactElement => (
  <Card.Root title={`Shots in ${scene.name}`}>
    <Card.Rows>
      {scene.shots.map((shot) => (
        <ShotLine key={shot.id} scene={scene} shot={shot} />
      ))}
    </Card.Rows>
  </Card.Root>
);

const ShotLine = ({ scene, shot }: { scene: Scene; shot: Shot }): ReactElement => {
  const { player, place, open, seek } = useStudio();
  const now = useMoment(player, (time) => time >= shot.start && time < shot.end);
  const page = { kind: "shot", scene: scene.script, id: shot.id } as const;
  return (
    <About place={page}>
      <Row.Root current={now}>
        <Row.Thumb src={scene.thumbs.at(scene.keys.findIndex((key) => key.shot === shot.id))} />
        <Row.Title
          onClick={(event) => {
            // On the page of a shot the others are pages too. On the stage they are places on the clock.
            if (place.kind === "stage" && howOf(event) === "here") seek(shot.start);
            else open(page, howOf(event));
          }}
        >
          {named(shot.id)}
        </Row.Title>
        <Row.End live>
          {lasting(shot.end - shot.start)}
          <IconButton
            icon="arrow-right"
            label="Open this shot"
            small
            onClick={(event) => {
              open(page, howOf(event));
            }}
          />
        </Row.End>
      </Row.Root>
    </About>
  );
};

/** What somebody does, and when. A press goes to that second. */
export const Deeds = ({ of, whose = false }: { of: readonly Deed[]; whose?: boolean }): ReactElement => (
  <div>
    {of.map((deed) => (
      <DeedLine key={`${deed.start} ${deed.who} ${deed.does}`} deed={deed} whose={whose} />
    ))}
  </div>
);

const DeedLine = ({ deed, whose }: { deed: Deed; whose: boolean }): ReactElement => {
  const { movie, player, seek } = useStudio();
  const now = useMoment(player, (time) => time >= deed.start - 0.05 && time < (deed.end ?? deed.start + 0.5));
  const person = movie.cast.find(({ name }) => name === deed.who);
  return (
    <Row.Root now={now}>
      <Row.Lead>
        <CraftMark of={deed.craft} />
      </Row.Lead>
      {whose && person ? <Avatar {...person} /> : undefined}
      <Row.Title
        title={`${deed.who} ${deed.does}`}
        onClick={() => {
          seek(deed.start);
        }}
      >
        {deed.line === undefined ? named(deed.does) : `“${deed.line}”`}
      </Row.Title>
      <Row.End>{clock(deed.start)}</Row.End>
    </Row.Root>
  );
};

/** A key frame as a tile: its picture, its reason, and who is in it. */
export const KeyTile = ({ scene, at }: { scene: Scene; at: number }): ReactElement | undefined => {
  const { player, open } = useStudio();
  const key = scene.keys.at(at);
  const now = useMoment(player, (time) => key !== undefined && isAt(time, key.film));
  if (!key) return undefined;
  const [wide, high] = scene.scene.picture;
  const place = { kind: "key", scene: scene.script, at } as const;
  return (
    <About place={place}>
      <Tile.Root now={now}>
        <Tile.Picture src={scene.thumbs.at(at)} shape={wide / high} />
        <Tile.Words>
          <Tile.Title
            icon={<KeyMark of={key} />}
            onClick={(event) => {
              open(place, howOf(event));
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

export const KeyTiles = ({ scene, of }: { scene: Scene; of: readonly number[] }): ReactElement => (
  <Tile.Grid least={220}>
    {of.map((at) => (
      <KeyTile key={at} scene={scene} at={at} />
    ))}
  </Tile.Grid>
);

/** The finished films of a scene. */
export const TakesCard = ({ scene }: { scene: Scene }): ReactElement | undefined => {
  const { player, open, seek } = useStudio();
  if (scene.takes.length === 0) return undefined;
  return (
    <Card.Root title="Takes">
      <Card.Rows>
        {scene.takes.map(({ name }) => {
          const place = { kind: "take", scene: scene.script, id: name } as const;
          return (
            <About key={name} place={place}>
              <Row.Root>
                <Row.Lead icon="take" />
                <Row.Title
                  onClick={(event) => {
                    const { time } = player;
                    open(place, howOf(event));
                    seek(time);
                  }}
                >
                  {name}
                </Row.Title>
              </Row.Root>
            </About>
          );
        })}
      </Card.Rows>
    </Card.Root>
  );
};
