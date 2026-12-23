import { Card, Chip, Page, Properties, Status, Text, Tile } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { Copy } from "../copy.tsx";
import { lasting, named, pictureOf, short } from "../desk.ts";
import { sceneMark } from "../marks.tsx";
import { sceneOf } from "../find.ts";
import type { Scene } from "../movie.ts";
import { Stage } from "../stage.tsx";
import { stateOfScene } from "../states.ts";
import { CAMERA, useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { chip, type Look, PeopleCard, PropsCard, TakesCard } from "./facts.tsx";
import { ShotTile } from "./tiles.tsx";

const styles = stylex.create({
  live: (shape: number) => ({
    marginTop: space.s16,
    aspectRatio: String(shape),
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: color.well,
    boxShadow: color.lift,
  }),
  facts: { paddingTop: space.s16 },
  place: { width: "100%", borderRadius: corner.small },
  prompt: {
    padding: space.s16,
    borderRadius: corner.row,
    backgroundColor: color.card,
    boxShadow: color.lift,
    whiteSpace: "pre-wrap",
    overflowWrap: "anywhere",
    userSelect: "text",
  },
});

/** A scene: it plays alone, and its shots stand under it. */
export const ScenePage = ({ script }: { script: string }): ReactElement | undefined => {
  const { movie } = useStudio();
  const narrow = useNarrow();
  const scene = sceneOf(movie, script);
  if (!scene) return undefined;
  const [wide, high] = scene.scene.picture;
  return (
    <Page.Column>
      <Page.Head>
        <Text as="h2" look="title">
          {`${scene.number}. ${scene.name}`}
        </Text>
      </Page.Head>
      {scene.own === "" ? undefined : <Text look="read">{scene.own}</Text>}
      {narrow ? (
        <div {...stylex.props(styles.facts)}>
          <SceneFacts scene={scene} look="bar" />
        </div>
      ) : undefined}
      <div {...stylex.props(styles.live(wide / high))}>
        <Stage name={CAMERA} through />
      </div>
      <Page.Part title="Shots">
        <Tile.Grid least={220}>
          {scene.shots.map((shot) => (
            <ShotTile key={shot.id} scene={scene} shot={shot} />
          ))}
        </Tile.Grid>
      </Page.Part>
      <Page.Part title="Words for the video model" end={<Copy text={scene.prompt} />}>
        <div {...stylex.props(styles.prompt)}>
          <Text>{scene.prompt}</Text>
        </div>
      </Page.Part>
    </Page.Column>
  );
};

const SceneFacts = ({ scene, look = "list" }: { scene: Scene; look?: Look }): ReactElement => {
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

export const SceneRail = ({ script }: { script: string }): ReactElement | undefined => {
  const { movie } = useStudio();
  const scene = sceneOf(movie, script);
  const place = scene && pictureOf(scene, "place");
  if (!scene) return undefined;
  return (
    <>
      <Card.Root title="Properties">
        <SceneFacts scene={scene} />
      </Card.Root>
      <PeopleCard title="In this scene" of={scene.shots} />
      <PropsCard title="Props" shots={scene.shots} of={movie.props} />
      <PropsCard title="Set dressing" shots={scene.shots} of={movie.dressing} />
      <TakesCard scene={scene} />
      {place === undefined ? undefined : (
        <Card.Root title="The place">
          <Card.Body>
            <img src={place} alt="The place" {...stylex.props(styles.place)} />
          </Card.Body>
        </Card.Root>
      )}
    </>
  );
};
