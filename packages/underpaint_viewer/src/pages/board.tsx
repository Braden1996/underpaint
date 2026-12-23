import { Button, List, Page, Status } from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useState } from "react";

import { named } from "../desk.ts";
import { stateOf } from "../states.ts";
import { useStudio } from "../studio.ts";
import { keysOf, KeyTiles } from "./facts.tsx";

const styles = stylex.create({
  page: { display: "flex", flexDirection: "column", flex: "1", minHeight: 0 },
  rest: { display: "flex", flex: "1", minHeight: 0 },
  tiles: { paddingBlock: space.s8 },
});

/** Every key frame as a picture, in the order of the film. */
export const Board = (): ReactElement => {
  const { desk } = useStudio();
  const [only, choose] = useState<string>();
  return (
    <div {...stylex.props(styles.page)}>
      <Page.Tools>
        <Button
          pressed={only === undefined}
          onClick={() => {
            choose(undefined);
          }}
        >
          All shots
        </Button>
        {desk.shots.map(({ id }) => (
          <Button
            key={id}
            pressed={only === id}
            onClick={() => {
              choose(id);
            }}
          >
            {named(id)}
          </Button>
        ))}
      </Page.Tools>
      <div {...stylex.props(styles.rest)}>
        <Page.Column wide flush>
          {desk.shots
            .filter(({ id }) => only === undefined || only === id)
            .map((shot) => {
              const { progress, share } = stateOf(desk, shot);
              const keys = keysOf(desk, shot.id);
              return (
                <List.Group
                  key={shot.id}
                  title={named(shot.id)}
                  tone={progress}
                  icon={<Status of={progress} share={share} />}
                  count={keys.length}
                >
                  <div {...stylex.props(styles.tiles)}>
                    <KeyTiles of={keys} />
                  </div>
                </List.Group>
              );
            })}
        </Page.Column>
      </div>
    </div>
  );
};
