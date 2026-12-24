import {
  Card,
  Floating,
  Flow,
  FlowItem,
  IconButton,
  List,
  Page,
  Row,
  Slider,
  Status,
  Text,
  Tile,
} from "@underpaint/design";
import { space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useEffect, useRef } from "react";

import { lasting, named, type Shot, short } from "../desk.ts";
import { Filmstrip } from "../filmstrip.tsx";
import { keysOf } from "../find.ts";
import { Faces } from "../marks.tsx";
import { About } from "../menus.tsx";
import type { Scene } from "../movie.ts";
import { useMoment } from "../player.ts";
import { facesIn, stateOfScene } from "../states.ts";
import { Stage } from "../stage.tsx";
import { useScene, useStudio } from "../studio.ts";
import { press } from "../twice.ts";
import { useNarrow } from "../width.ts";
import { pinched } from "../zoom.ts";
import { LayoutSwitch } from "./seen.tsx";
import { Gist, ShotTile } from "./tiles.tsx";
import { DressTool } from "./tools.tsx";

const styles = stylex.create({
  page: { display: "flex", flexDirection: "column", flex: "1", minHeight: 0 },
  rest: { position: "relative", display: "flex", flex: "1", minHeight: 0 },
  shots: { paddingInline: space.s6, paddingBottom: space.s6 },
  gist: { flex: "1 1 0", overflow: "hidden" },
});

/** The least and the most that a picture may be wide. */
const SIZES = [110, 420] as const;

export const BoardTools = (): ReactElement => {
  const { layouts, least, second, show } = useStudio();
  return (
    <>
      {layouts.board === "gallery" ? (
        <Slider
          label="Size of the pictures"
          from={SIZES[0]}
          to={SIZES[1]}
          value={least}
          onChange={(next) => {
            show({ least: next });
          }}
        />
      ) : undefined}
      <LayoutSwitch of="board" small={false} />
      <DressTool />
      <IconButton
        icon="float"
        label={second.on ? "Hide the film" : "Show the film"}
        hotkey="V"
        pressed={second.on}
        onClick={() => {
          show({ second: { ...second, on: !second.on } });
        }}
      />
    </>
  );
};

/** The film itself, in a corner of the storyboard, so that whoever plays it there sees it. */
const Preview = (): ReactElement | undefined => {
  const { second, show, send } = useStudio();
  const [wide, high] = useScene().scene.picture;
  if (!second.on) return undefined;
  return (
    <Floating
      title="Camera"
      shape={wide / high}
      seat={{ ...second, corner: second.corner === "top-left" ? "bottom-left" : "bottom-right" }}
      onSeat={(seat) => {
        show({ second: { ...second, ...seat } });
      }}
      tools={
        <>
          <IconButton
            icon="fit"
            label="Go to the stage"
            hotkey="1"
            small
            look="floating"
            onClick={() => {
              send({ type: "watch" });
            }}
          />
          <IconButton
            icon="close"
            label="Hide the film"
            hotkey="V"
            small
            look="floating"
            onClick={() => {
              show({ second: { ...second, on: false } });
            }}
          />
        </>
      }
    >
      <Stage look="camera" />
    </Floating>
  );
};

/** The movie from its first second to its last: all of it as one strip, and under it every scene with its shots. */
export const Board = (): ReactElement => {
  const { movie, layouts, least, show } = useStudio();
  const scenes = useRef(new Map<string, HTMLElement>());
  const rest = useRef<HTMLDivElement>(null);
  const isGallery = layouts.board === "gallery";
  useEffect(() => {
    if (!rest.current || !isGallery) return undefined;
    return pinched(rest.current, (by) => {
      show({ least: Math.min(SIZES[1], Math.max(SIZES[0], least * by)) });
    });
  }, [least, show, isGallery]);
  const marked = (scene: Scene, shown: ReactElement): ReactElement => (
    <section
      key={scene.script}
      ref={(place) => {
        if (place) scenes.current.set(scene.script, place);
        else scenes.current.delete(scene.script);
      }}
      aria-label={scene.name}
    >
      {shown}
    </section>
  );
  return (
    <div {...stylex.props(styles.page)}>
      <Filmstrip
        onScene={(scene) => {
          scenes.current.get(scene.script)?.scrollIntoView({ block: "start", behavior: "smooth" });
        }}
      />
      <div ref={rest} {...stylex.props(styles.rest)}>
        <Page.Column wide flush heads={!isGallery}>
          {isGallery ? (
            <Flow least={least}>
              {movie.scenes.map((scene) => (
                <FlowItem key={scene.script} count={scene.shots.length} least={least}>
                  {marked(scene, <SceneCard scene={scene} />)}
                </FlowItem>
              ))}
            </Flow>
          ) : (
            movie.scenes.map((scene) => marked(scene, <SceneRows scene={scene} />))
          )}
        </Page.Column>
        <Preview />
      </div>
    </div>
  );
};

const PlayScene = ({ scene }: { scene: Scene }): ReactElement => {
  const studio = useStudio();
  return (
    <IconButton
      icon="play"
      label="Watch this scene"
      small
      onClick={(event) => {
        press(studio, { kind: "scene", scene: scene.script }, event);
      }}
    />
  );
};

/** A scene as a card of its shots. A press on its name plays it. */
const SceneCard = ({ scene }: { scene: Scene }): ReactElement => {
  const studio = useStudio();
  const { progress, share } = stateOfScene(scene);
  const place = { kind: "scene", scene: scene.script } as const;
  return (
    <About place={place}>
      <Card.Plain
        title={`${scene.number}. ${scene.name}`}
        icon={<Status of={progress} share={share} />}
        onClick={(event) => {
          press(studio, place, event);
        }}
        end={
          <Text as="span" look="time">
            {lasting(scene.end - scene.start)}
          </Text>
        }
      >
        <div {...stylex.props(styles.shots)}>
          <Tile.Fill least={studio.least}>
            {scene.shots.map((shot) => (
              <ShotTile key={shot.id} scene={scene} shot={shot} least={studio.least} />
            ))}
          </Tile.Fill>
        </div>
      </Card.Plain>
    </About>
  );
};

/** A scene as a list of its shots. */
const SceneRows = ({ scene }: { scene: Scene }): ReactElement => {
  const narrow = useNarrow();
  const { progress, share } = stateOfScene(scene);
  return (
    <List.Group
      title={`${scene.number}. ${scene.name}`}
      tone={progress}
      icon={<Status of={progress} share={share} />}
      detail={narrow ? undefined : scene.setting}
      end={
        <>
          <Text as="span" look="time">
            {`${short(scene.start)}, ${lasting(scene.end - scene.start)}`}
          </Text>
          <PlayScene scene={scene} />
        </>
      }
    >
      {scene.shots.map((shot) => (
        <ShotRow key={shot.id} scene={scene} shot={shot} />
      ))}
    </List.Group>
  );
};

const ShotRow = ({ scene, shot }: { scene: Scene; shot: Shot }): ReactElement => {
  const studio = useStudio();
  const narrow = useNarrow();
  const now = useMoment(studio.player, (time) => time >= shot.start && time < shot.end);
  const place = { kind: "shot", scene: scene.script, id: shot.id } as const;
  return (
    <About place={place}>
      <Row.Root look="list" current={now}>
        <Row.Thumb src={scene.thumbs.at(keysOf(scene, shot.id).at(0) ?? 0)} />
        <Row.Title
          strong
          onClick={(event) => {
            press(studio, place, event);
          }}
        >
          {named(shot.id)}
        </Row.Title>
        {narrow ? undefined : (
          <div {...stylex.props(styles.gist)}>
            <Gist of={shot} />
          </div>
        )}
        <Row.End>
          <Faces of={facesIn(scene, shot)} />
          {lasting(shot.end - shot.start)}
        </Row.End>
      </Row.Root>
    </About>
  );
};
