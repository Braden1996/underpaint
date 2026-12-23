import { IconButton, List, Page, Status, Text, Tile } from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useRef } from "react";

import { lasting, short } from "../desk.ts";
import { Filmstrip } from "../filmstrip.tsx";
import { Faces } from "../marks.tsx";
import type { Scene } from "../movie.ts";
import { facesIn, stateOfScene } from "../states.ts";
import { howOf, playAlone, useStudio } from "../studio.ts";
import { useNarrow } from "../width.ts";
import { ShotTile } from "./tiles.tsx";

const styles = stylex.create({
  page: { display: "flex", flexDirection: "column", flex: "1", minHeight: 0 },
  rest: { display: "flex", flex: "1", minHeight: 0 },
  shots: { paddingBlock: space.s8, paddingBottom: space.s16 },
});

/** The movie from its first second to its last: all of it as one strip, and under it every scene with its shots. */
export const Board = (): ReactElement => {
  const { movie } = useStudio();
  const bands = useRef(new Map<string, HTMLElement>());
  return (
    <div {...stylex.props(styles.page)}>
      <Filmstrip
        onScene={(scene) => {
          bands.current.get(scene.script)?.scrollIntoView({ block: "start", behavior: "smooth" });
        }}
      />
      <div {...stylex.props(styles.rest)}>
        <Page.Column wide flush>
          {movie.scenes.map((scene) => (
            <section
              key={scene.script}
              ref={(band) => {
                if (band) bands.current.set(scene.script, band);
                else bands.current.delete(scene.script);
              }}
              aria-label={scene.name}
            >
              <Band scene={scene} />
            </section>
          ))}
        </Page.Column>
      </div>
    </div>
  );
};

const Band = ({ scene }: { scene: Scene }): ReactElement => {
  const studio = useStudio();
  const narrow = useNarrow();
  const { progress, share } = stateOfScene(scene);
  const place = { kind: "scene", scene: scene.script } as const;
  const faces = [...new Set(scene.shots.flatMap((shot) => facesIn(scene, shot)))];
  return (
    <List.Group
      title={`${scene.number}. ${scene.name}`}
      tone={progress}
      icon={<Status of={progress} share={share} />}
      detail={narrow ? undefined : scene.setting}
      end={
        <>
          <Faces of={faces} />
          <Text as="span" look="time">
            {`${short(scene.start)}, ${lasting(scene.end - scene.start)}`}
          </Text>
          <IconButton
            icon="play"
            label="Play this scene alone"
            small
            onClick={() => {
              playAlone(studio, place);
            }}
          />
          <IconButton
            icon="arrow-right"
            label="Open this scene"
            small
            onClick={(event) => {
              studio.open(place, howOf(event));
            }}
          />
        </>
      }
    >
      <div {...stylex.props(styles.shots)}>
        <Tile.Grid least={232}>
          {scene.shots.map((shot) => (
            <ShotTile key={shot.id} scene={scene} shot={shot} />
          ))}
        </Tile.Grid>
      </div>
    </List.Group>
  );
};
