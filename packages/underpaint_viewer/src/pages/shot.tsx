import { Card, Page, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { lasting, named, pictureOf, type Shot } from "../desk.ts";
import { keysOf } from "../find.ts";
import type { Scene } from "../movie.ts";
import { SoundsCard } from "../sounds.tsx";
import { Stage } from "../stage.tsx";
import { useNarrow } from "../width.ts";
import { Deeds, ShotFacts, TakesCard } from "./facts.tsx";
import { SeenCard, ShotsCard } from "./seen.tsx";
import { KeyTiles } from "./tiles.tsx";

const styles = stylex.create({
  head: { display: "flex", alignItems: "baseline", gap: space.s12, paddingBottom: space.s16 },
  live: (shape: number) => ({
    aspectRatio: String(shape),
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: color.well,
    boxShadow: color.lift,
  }),
  facts: { paddingBottom: space.s16 },
  room: { width: "100%", borderRadius: corner.small },
});

interface Props {
  scene: Scene;
  shot: Shot;
}

/** A shot as its camera sees it. It plays alone here. Under it are its key frames, and the action. */
export const ShotPage = ({ scene, shot }: Props): ReactElement => {
  const narrow = useNarrow();
  const [wide, high] = scene.scene.picture;
  return (
    <Page.Column>
      <div {...stylex.props(styles.head)}>
        <Text as="h2" look="title">
          {named(shot.id)}
        </Text>
        <Text as="span" look="read">
          {lasting(shot.end - shot.start)}
        </Text>
      </div>
      {narrow ? (
        <div {...stylex.props(styles.facts)}>
          <ShotFacts scene={scene} shot={shot} look="bar" />
        </div>
      ) : undefined}
      <div {...stylex.props(styles.live(wide / high))}>
        <Stage through />
      </div>
      <Page.Part title="Key frames">
        <KeyTiles scene={scene} of={keysOf(scene, shot.id)} />
      </Page.Part>
      <Page.Part title="Action">
        <Deeds of={shot.deeds} whose />
      </Page.Part>
    </Page.Column>
  );
};

export const ShotRail = ({ scene, shot }: Props): ReactElement => {
  const room = pictureOf(scene, shot.id);
  return (
    <>
      <Card.Root title="Properties">
        <ShotFacts scene={scene} shot={shot} />
      </Card.Root>
      <SeenCard title="In this shot" of={[shot]} />
      <SoundsCard scene={scene} of={[shot]} />
      <ShotsCard scene={scene} />
      {room === undefined ? undefined : (
        <Card.Root title="The empty room">
          <Card.Body>
            <img src={room} alt={`The room from the camera of ${named(shot.id)}`} {...stylex.props(styles.room)} />
          </Card.Body>
        </Card.Root>
      )}
      <TakesCard scene={scene} />
    </>
  );
};
