import { Card, Page, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { named, pictureOf } from "../desk.ts";
import { Stage } from "../stage.tsx";
import { seenIn } from "../states.ts";
import { CAMERA, useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { CastCard, Deeds, keysOf, KeyTiles, ShotFacts, shotOf, TakesCard } from "./facts.tsx";

const styles = stylex.create({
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

/** A shot as its camera sees it, its key frames, and what happens in it. */
export const ShotPage = ({ id }: { id: string }): ReactElement | undefined => {
  const { desk } = useStudio();
  const narrow = useNarrow();
  const shot = shotOf(desk, id);
  if (!shot) return undefined;
  const [wide, high] = desk.scene.picture;
  return (
    <Page.Column>
      <Page.Head>
        <Text as="h2" look="title">
          {named(id)}
        </Text>
      </Page.Head>
      {narrow ? (
        <div {...stylex.props(styles.facts)}>
          <ShotFacts shot={shot} look="bar" />
        </div>
      ) : undefined}
      <div {...stylex.props(styles.live(wide / high))}>
        <Stage name={CAMERA} through />
      </div>
      <Page.Part title="Key frames">
        <KeyTiles of={keysOf(desk, id)} />
      </Page.Part>
      <Page.Part title="What happens">
        <Deeds of={shot.deeds} whose />
      </Page.Part>
    </Page.Column>
  );
};

export const ShotRail = ({ id }: { id: string }): ReactElement | undefined => {
  const { desk } = useStudio();
  const shot = shotOf(desk, id);
  const room = pictureOf(desk, id);
  if (!shot) return undefined;
  return (
    <>
      <Card.Root title="Properties">
        <ShotFacts shot={shot} />
      </Card.Root>
      <CastCard title="In this shot" of={seenIn(desk, id)} />
      {room === undefined ? undefined : (
        <Card.Root title="The empty room">
          <Card.Body>
            <img src={room} alt={`The room from the camera of ${named(id)}`} {...stylex.props(styles.room)} />
          </Card.Body>
        </Card.Root>
      )}
      <TakesCard />
    </>
  );
};
