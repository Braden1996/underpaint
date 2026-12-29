import * as stylex from "@stylexjs/stylex";
import { Avatar, Button, Card, Chip, Properties, Row, Status, Text } from "@underpaint/design";
import type { ReactElement, ReactNode } from "react";

import { clock, type Deed, lasting, named, type Shot, short } from "../desk.ts";
import { filmed } from "../find.ts";
import { lenses } from "../kinds.ts";
import { CraftMark, sceneMark } from "../marks.tsx";
import { About } from "../menus.tsx";
import { faceOf } from "../faces.ts";
import type { Scene } from "../movie.ts";
import { useMoment } from "../player.ts";
import { stateOf, stateOfScene } from "../states.ts";
import { reach, useStudio } from "../studio.ts";

const styles = stylex.create({
  notes: { maxHeight: "100%", overflowY: "auto", overflowWrap: "anywhere" },
});

/** Keep suggestions beside the edit. The Problems page and the approval state use findings alone. */
export const DirectingNotes = ({ scene, shot }: { scene: Scene; shot: Shot | undefined }): ReactNode => {
  const { seek } = useStudio();
  const from = scene.scene.shots.find(({ id }) => id === shot?.id)?.from;
  const notes = scene.advice?.map((note) => {
    const [start, end] = note.sceneSeconds;
    if (shot && from !== undefined && (end <= from || start >= from + (shot.end - shot.start))) return undefined;
    const at = shot && from !== undefined ? shot.start + Math.max(0, start - from) : filmed(scene, start);
    return (
      <Card.Root
        key={`${note.beat} ${note.code} ${note.reason}`}
        title={`Directing idea · ${named(note.beat)}`}
        span={2}
        end={
          <Button
            small
            look="plain"
            onClick={() => {
              seek(at);
            }}
          >
            {`${start.toFixed(2)}–${end.toFixed(2)} s`}
          </Button>
        }
      >
        <div {...stylex.props(styles.notes)}>
          <Card.Body>
            <Text look="strong">{note.reason}</Text>
            <Text>{note.try}</Text>
            <Text look="note">{note.tradeoff}</Text>
          </Card.Body>
        </div>
      </Card.Root>
    );
  });
  return (
    <>
      {shot?.rig !== undefined && (
        <Card.Root title="Camera rig">
          <div {...stylex.props(styles.notes)}>
            <Card.Body>
              <Text>{shot.rig}</Text>
            </Card.Body>
          </div>
        </Card.Root>
      )}
      {notes}
    </>
  );
};

export const ShotFacts = ({ scene, shot }: { scene: Scene; shot: Shot }): ReactElement => {
  const plan = scene.scene.shots.find(({ id }) => id === shot.id);
  const state = stateOf(scene, shot);
  const said = [
    ["size", named(plan?.size ?? "")],
    ["lens", `${plan?.lens ?? 35} mm`],
    ["angle", plan?.path || shot.rig !== undefined ? "" : named(plan?.angle ?? "")],
    ["side", plan?.path || shot.rig !== undefined ? "" : named(plan?.side ?? "")],
    ["path", plan?.path ? "Its own way" : ""],
    ["operator", named(plan?.operator ?? "tripod")],
  ] as const;
  return (
    <Properties.Root>
      <Properties.Item name="Duration">
        <Chip look="bare" icon="clock">
          <strong>{lasting(shot.end - shot.start)}</strong>
        </Chip>
        <Text as="span" look="time">{`from ${clock(shot.start)}`}</Text>
      </Properties.Item>
      {said.map(([of, value]) =>
        value === "" ? undefined : (
          <Properties.Item key={of} name={lenses[of].name}>
            <Chip look="bare" icon={lenses[of].icon}>
              {value}
            </Chip>
          </Properties.Item>
        ),
      )}
      <Properties.Item name="Status">
        <Chip look="bare" icon={<Status of={state.progress} share={state.share} />}>
          {state.name}
        </Chip>
      </Properties.Item>
    </Properties.Root>
  );
};

export const SceneFacts = ({ scene }: { scene: Scene }): ReactElement => {
  const state = stateOfScene(scene);
  const { light, ground, picture } = scene.scene;
  return (
    <Properties.Root>
      <Properties.Item name="Duration">
        <Chip look="bare" icon="clock">
          <strong>{lasting(scene.end - scene.start)}</strong>
        </Chip>
        <Text as="span" look="time">{`from ${short(scene.start)}`}</Text>
      </Properties.Item>
      <Properties.Item name="Shots">
        <Chip look="bare" icon="camera">
          {`${scene.shots.length} ${scene.shots.length === 1 ? "shot" : "shots"}, ${scene.keys.length} key frames`}
        </Chip>
      </Properties.Item>
      {light?.sky === undefined ? undefined : (
        <Properties.Item name="Sky">
          <Chip look="bare" icon="sun">
            {named(light.sky)}
          </Chip>
        </Properties.Item>
      )}
      {ground === undefined ? undefined : (
        <Properties.Item name="Ground">
          <Chip look="bare" icon="layers">
            {named(ground.material)}
          </Chip>
        </Properties.Item>
      )}
      <Properties.Item name="Picture">
        <Chip look="bare" icon="size">
          {picture.join(" × ")}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Script">
        <Chip look="bare" icon={sceneMark(scene.script)}>
          {scene.script}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Status">
        <Chip look="bare" icon={<Status of={state.progress} share={state.share} />}>
          {state.name}
        </Chip>
      </Properties.Item>
    </Properties.Root>
  );
};

/** What somebody does, and when. A press goes to that second. */
export const Deeds = ({ of, whose = false }: { of: readonly Deed[]; whose?: boolean }): ReactElement => (
  <>
    {of.map((deed) => (
      <DeedLine key={`${deed.start} ${deed.who} ${deed.does}`} deed={deed} whose={whose} />
    ))}
  </>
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
  const studio = useStudio();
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
                    reach(studio, place, event);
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
