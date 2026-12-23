import { Button, Card, Chip, Icon, Page, Properties, Row, Status, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { named, pictureOf, seconds } from "../desk.ts";
import { sceneMark } from "../marks.tsx";
import { stateOfScene } from "../states.ts";
import { useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { CastCard, TakesCard } from "./facts.tsx";

const styles = stylex.create({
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

/** The scene in words: how it looks, what stands in it, and what a video model is told. */
export const Brief = (): ReactElement => {
  const { desk } = useStudio();
  const narrow = useNarrow();
  const things = desk.scene.props.filter(({ look }) => look !== undefined);
  return (
    <Page.Column>
      <Page.Head>
        <Text as="h2" look="title">
          {named(desk.scene.id)}
        </Text>
      </Page.Head>
      <Text look="read">{desk.scene.look}</Text>
      {narrow ? (
        <div {...stylex.props(styles.facts)}>
          <SceneFacts look="bar" />
        </div>
      ) : undefined}
      <Page.Part title="Words for the video model" end={<Copy text={desk.prompt} />}>
        <div {...stylex.props(styles.prompt)}>
          <Text>{desk.prompt}</Text>
        </div>
      </Page.Part>
      <Page.Part title="Props">
        {things.map(({ id, look, colour }) => (
          <Row.Root key={id}>
            <Row.Lead>
              <Icon name="prop" />
            </Row.Lead>
            <Text as="span" look="strong" cut>
              {named(id)}
            </Text>
            <Row.Detail>{look}</Row.Detail>
            {colour === undefined ? undefined : (
              <Row.End>
                <Swatch colour={colour} />
              </Row.End>
            )}
          </Row.Root>
        ))}
      </Page.Part>
    </Page.Column>
  );
};

const dot = stylex.create({
  paint: (colour: string) => ({
    width: "12px",
    height: "12px",
    borderRadius: corner.round,
    backgroundColor: colour,
    boxShadow: `inset 0 0 0 0.5px ${color.edge}`,
  }),
});

const Swatch = ({ colour }: { colour: string }): ReactElement => <i {...stylex.props(dot.paint(colour))} />;

const SceneFacts = ({ look = "list" }: { look?: "list" | "bar" }): ReactElement => {
  const { desk, open } = useStudio();
  const chip = look === "list" ? "bare" : "fill";
  const state = stateOfScene(desk);
  return (
    <Properties.Root look={look}>
      <Properties.Item name="Status">
        <Chip look={chip} icon={<Status of={state.progress} share={state.share} />}>
          {state.name}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Script">
        <Chip look={chip} icon={sceneMark(desk.script)}>
          {desk.script}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Length">
        <Chip look={chip} icon="clock">
          {`${seconds(desk).toFixed(1)} s`}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Shots">
        <Chip
          look={chip}
          icon="shots"
          onClick={() => {
            open({ kind: "shots" });
          }}
        >
          {`${desk.shots.length} shots, ${desk.keys.length} key frames`}
        </Chip>
      </Properties.Item>
      <Properties.Item name="Picture">
        <Chip look={chip} icon="size">
          {desk.scene.picture.join(" × ")}
        </Chip>
      </Properties.Item>
      {desk.scene.light?.sky === undefined ? undefined : (
        <Properties.Item name="Sky">
          <Chip look={chip} icon="sun">
            {named(desk.scene.light.sky)}
          </Chip>
        </Properties.Item>
      )}
    </Properties.Root>
  );
};

export const BriefRail = (): ReactElement => {
  const { desk } = useStudio();
  const place = pictureOf(desk, "place");
  return (
    <>
      <Card.Root title="Properties">
        <SceneFacts />
      </Card.Root>
      <CastCard title="Cast" of={desk.people.map(({ id }) => id)} />
      <TakesCard />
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

const Copy = ({ text }: { text: string }): ReactElement => {
  const [done, finish] = useState(false);
  const copy = async (): Promise<void> => {
    try {
      await navigator.clipboard.writeText(text);
      finish(true);
      setTimeout(finish, 1500, false);
    } catch {
      // A page inside another page may not have the right to copy. The words can still be selected.
    }
  };
  return (
    <Button
      small
      icon={done ? "check" : "copy"}
      onClick={() => {
        void copy();
      }}
    >
      {done ? "Copied" : "Copy"}
    </Button>
  );
};
