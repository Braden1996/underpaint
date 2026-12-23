import { Avatar, Card, Chip, Properties, Row, Status, Text, Weight } from "@underpaint/design";
import type { ReactElement } from "react";

import { clock, type Deed, lasting, named, type Shot, short } from "../desk.ts";
import { shotOf } from "../find.ts";
import { kinds, lenses } from "../kinds.ts";
import { CraftMark, KeyMark, sceneMark } from "../marks.tsx";
import { About } from "../menus.tsx";
import { faceOf } from "../faces.ts";
import type { Scene } from "../movie.ts";
import { useMoment } from "../player.ts";
import { stateOf, stateOfScene, weightOf } from "../states.ts";
import { howOf, useStudio } from "../studio.ts";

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

export const SceneFacts = ({ scene, look = "list" }: { scene: Scene; look?: Look }): ReactElement => {
  const state = stateOfScene(scene);
  const { light, ground, picture } = scene.scene;
  return (
    <Properties.Root look={look}>
      <Properties.Item name="Duration">
        <Chip look={chip(look)} icon="clock">
          <strong>{lasting(scene.end - scene.start)}</strong>
        </Chip>
        <Text as="span" look="time">{`from ${short(scene.start)}`}</Text>
      </Properties.Item>
      <Properties.Item name="Shots">
        <Chip look={chip(look)} icon="camera">
          {`${scene.shots.length} ${scene.shots.length === 1 ? "shot" : "shots"}, ${scene.keys.length} key frames`}
        </Chip>
      </Properties.Item>
      {light?.sky === undefined ? undefined : (
        <Properties.Item name="Sky">
          <Chip look={chip(look)} icon="sun">
            {named(light.sky)}
          </Chip>
        </Properties.Item>
      )}
      {ground === undefined ? undefined : (
        <Properties.Item name="Ground">
          <Chip look={chip(look)} icon="layers">
            {named(ground.material)}
          </Chip>
        </Properties.Item>
      )}
      <Properties.Item name="Picture">
        <Chip look={chip(look)} icon="size">
          {picture.join(" × ")}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Script">
        <Chip look={chip(look)} icon={sceneMark(scene.script)}>
          {scene.script}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Status">
        <Chip look={chip(look)} icon={<Status of={state.progress} share={state.share} />}>
          {state.name}
        </Chip>
      </Properties.Item>
    </Properties.Root>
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
      {whose && person ? <Avatar {...faceOf(person)} /> : undefined}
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
