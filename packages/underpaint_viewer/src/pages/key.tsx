import { Card, IconButton, Page, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { CastCard, Deeds, KeyFacts, shotOf } from "./facts.tsx";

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

/** A key frame: its picture, why it is one, and what a picture of it settles for a video model. */
export const KeyPage = ({ at }: { at: number }): ReactElement | undefined => {
  const { desk } = useStudio();
  const narrow = useNarrow();
  const key = desk.keys[at];
  if (!key) return undefined;
  const deeds = shotOf(desk, key.shot)?.deeds.filter(
    ({ start, end }) => start <= key.film + 0.25 && (end ?? start + 0.5) >= key.film - 0.05,
  );
  return (
    <Page.Column>
      <img src={desk.stills[at]} alt={key.why} {...stylex.props(styles.still)} />
      <div {...stylex.props(styles.words)}>
        <Text as="h2" look="title">
          {key.why}
        </Text>
        <Text look="read">{key.fixes}</Text>
      </div>
      {narrow ? (
        <div {...stylex.props(styles.facts)}>
          <KeyFacts at={at} look="bar" />
        </div>
      ) : undefined}
      {deeds && deeds.length > 0 ? (
        <Page.Part title="At this moment">
          <Deeds of={deeds} whose />
        </Page.Part>
      ) : undefined}
    </Page.Column>
  );
};

export const KeyRail = ({ at }: { at: number }): ReactElement => {
  const { desk } = useStudio();
  return (
    <>
      <Card.Root title="Properties">
        <KeyFacts at={at} />
      </Card.Root>
      <CastCard title="In the picture" of={desk.keys[at]?.people ?? []} />
    </>
  );
};

/** Which of them this is, and the ways to the next and the one before. */
export const KeySteps = ({ at }: { at: number }): ReactElement => {
  const { desk, open } = useStudio();
  const last = desk.keys.length - 1;
  return (
    <>
      <span {...stylex.props(styles.count)}>
        <Text as="span" look="note">
          {`${at + 1} / ${last + 1}`}
        </Text>
      </span>
      <IconButton
        icon="down"
        label="Next key frame"
        hotkey="↓"
        disabled={at === last}
        onClick={() => {
          open({ kind: "key", at: at + 1 });
        }}
      />
      <IconButton
        icon="up"
        label="Key frame before"
        hotkey="↑"
        disabled={at === 0}
        onClick={() => {
          open({ kind: "key", at: at - 1 });
        }}
      />
    </>
  );
};
