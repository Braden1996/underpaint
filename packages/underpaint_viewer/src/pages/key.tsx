import { Card, IconButton, Page, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { shotOf } from "../find.ts";
import type { Scene } from "../movie.ts";
import { step, useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { Deeds, KeyFacts, PeopleCard, ShotsCard } from "./facts.tsx";

const styles = stylex.create({
  still: {
    width: "100%",
    marginBottom: space.s24,
    borderRadius: corner.row,
    backgroundColor: color.well,
    boxShadow: color.lift,
  },
  words: { display: "flex", flexDirection: "column", gap: space.s8 },
  facts: { paddingTop: space.s16 },
  count: { paddingRight: space.s4 },
});

interface Props {
  scene: Scene;
  at: number;
}

/** A key frame: its picture, why it is one, and what a picture of it settles for a video model. */
export const KeyPage = ({ scene, at }: Props): ReactElement | undefined => {
  const narrow = useNarrow();
  const key = scene.keys.at(at);
  if (!key) return undefined;
  const deeds = shotOf(scene, key.shot)?.deeds.filter(
    ({ start, end }) => start <= key.film + 0.25 && (end ?? start + 0.5) >= key.film - 0.05,
  );
  return (
    <Page.Column>
      <img src={scene.stills.at(at)} alt={key.why} {...stylex.props(styles.still)} />
      <div {...stylex.props(styles.words)}>
        <Text as="h2" look="title">
          {key.why}
        </Text>
        <Text look="read">
          {key.paint
            ? `A picture of this moment settles what the guide film cannot say: ${lower(key.fixes)}.`
            : "This moment is here for whoever reads the storyboard. A video model does better with few pictures, so it gets none of this one."}
        </Text>
      </div>
      {narrow ? (
        <div {...stylex.props(styles.facts)}>
          <KeyFacts scene={scene} at={at} look="bar" />
        </div>
      ) : undefined}
      {deeds && deeds.length > 0 ? (
        <Page.Part title="Action at this moment">
          <Deeds of={deeds} whose />
        </Page.Part>
      ) : undefined}
    </Page.Column>
  );
};

const lower = (words: string): string => words.charAt(0).toLowerCase() + words.slice(1);

export const KeyRail = ({ scene, at }: Props): ReactElement => {
  const shot = shotOf(scene, scene.keys.at(at)?.shot ?? "");
  return (
    <>
      <Card.Root title="Properties">
        <KeyFacts scene={scene} at={at} />
      </Card.Root>
      {shot ? <PeopleCard title="In this shot" of={[shot]} /> : undefined}
      <ShotsCard scene={scene} />
    </>
  );
};

/** Which of them this is, and the ways to the next and the one before. */
export const KeySteps = ({ scene, at }: Props): ReactElement => {
  const studio = useStudio();
  const { frames } = studio.movie;
  const here = frames.findIndex((frame) => frame.scene === scene && frame.at === at);
  const turn = (way: 1 | -1) => () => {
    step(studio, way);
  };
  return (
    <>
      <span {...stylex.props(styles.count)}>
        <Text as="span" look="note">
          {`${here + 1} / ${frames.length}`}
        </Text>
      </span>
      <IconButton
        icon="down"
        label="Next key frame"
        hotkey="↓"
        disabled={here === frames.length - 1}
        onClick={turn(1)}
      />
      <IconButton icon="up" label="Key frame before" hotkey="↑" disabled={here === 0} onClick={turn(-1)} />
    </>
  );
};
