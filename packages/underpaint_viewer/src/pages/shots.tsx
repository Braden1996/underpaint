import { Chip, List, Page, Row, Status, Text, Tree } from "@underpaint/design";
import { corner } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { clock, named, type Shot } from "../desk.ts";
import { Faces, KindMark, ShotMark, WeightMark } from "../marks.tsx";
import { About } from "../menus.tsx";
import { ORDER, seenIn, stateOf } from "../states.ts";
import { howOf, useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { keysOf } from "./facts.tsx";

const styles = stylex.create({
  still: { height: "28px", borderRadius: corner.small },
  time: { width: "48px", textAlign: "end" },
});

/** Every shot with its key frames under it, by how far it is. */
export const ShotList = (): ReactElement => {
  const { desk } = useStudio();
  const shots = desk.shots.map((shot) => ({ shot, state: stateOf(desk, shot) }));
  return (
    <Page.Column wide>
      {ORDER.map((name) => {
        const inside = shots.filter(({ state }) => state.name === name);
        const [first] = inside;
        if (!first) return undefined;
        const { progress, share } = first.state;
        return (
          <List.Group
            key={name}
            title={name}
            tone={progress}
            icon={<Status of={progress} share={share} />}
            count={inside.length}
          >
            <Tree.Root label={name} indent={24}>
              {inside.map(({ shot }) => (
                <ShotLine key={shot.id} shot={shot} />
              ))}
            </Tree.Root>
          </List.Group>
        );
      })}
    </Page.Column>
  );
};

const Time = ({ of }: { of: number }): ReactElement => (
  <span {...stylex.props(styles.time)}>
    <Text as="span" look="time">
      {clock(of)}
    </Text>
  </span>
);

const ShotLine = ({ shot }: { shot: Shot }): ReactElement => {
  const { desk, open } = useStudio();
  const narrow = useNarrow();
  const plan = desk.scene.shots.find(({ id }) => id === shot.id);
  return (
    <Tree.Item
      row={
        <About place={{ kind: "shot", id: shot.id }}>
          <Row.Root look="list">
            <Row.Lead>
              <ShotMark shot={shot} />
            </Row.Lead>
            <Row.Title
              strong
              onClick={(event) => {
                open({ kind: "shot", id: shot.id }, howOf(event));
              }}
            >
              {named(shot.id)}
            </Row.Title>
            <Tree.Toggle of={named(shot.id)} />
            <Row.End>
              {narrow ? undefined : (
                <>
                  <Chip look="outline" icon="size">
                    {named(plan?.size ?? "")}
                  </Chip>
                  <Chip look="outline" icon="lens">{`${plan?.lens ?? 35} mm`}</Chip>
                </>
              )}
              <Faces of={seenIn(desk, shot.id)} />
              <Time of={shot.start} />
            </Row.End>
          </Row.Root>
        </About>
      }
    >
      <Tree.Children row={44}>
        {keysOf(desk, shot.id).map((at) => (
          <Tree.Item key={at} row={<KeyLine at={at} />} />
        ))}
      </Tree.Children>
    </Tree.Item>
  );
};

const KeyLine = ({ at }: { at: number }): ReactElement | undefined => {
  const { desk, open } = useStudio();
  const narrow = useNarrow();
  const key = desk.keys[at];
  if (!key) return undefined;
  return (
    <About place={{ kind: "key", at }}>
      <Row.Root look="list">
        <Row.Lead>
          <WeightMark of={key} />
        </Row.Lead>
        <KindMark of={key} />
        <Row.Title
          strong
          onClick={(event) => {
            open({ kind: "key", at }, howOf(event));
          }}
        >
          {key.why}
        </Row.Title>
        <Row.End>
          <img src={desk.stills[at]} alt="" {...stylex.props(styles.still)} />
          {narrow ? undefined : <Faces of={key.people} />}
          <Time of={key.film} />
        </Row.End>
      </Row.Root>
    </About>
  );
};
