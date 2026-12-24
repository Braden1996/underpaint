import { Card, Page, Text, Tile } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { Copy } from "../copy.tsx";
import { pictureOf } from "../desk.ts";
import { sceneOf } from "../find.ts";
import { SoundsCard } from "../sounds.tsx";
import { Stage } from "../stage.tsx";
import { useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { SceneFacts, TakesCard } from "./facts.tsx";
import { SeenCard } from "./seen.tsx";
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
        <Stage through />
      </div>
      <Page.Part title="Shots">
        <Tile.Grid least={170}>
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
      <SeenCard title="In this scene" of={scene.shots} />
      <SoundsCard scene={scene} of={scene.shots} />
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
