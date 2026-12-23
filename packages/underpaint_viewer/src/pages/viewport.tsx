import { Button, Card, IconButton, Page, type Segment, Segments, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useLayoutEffect, useRef, useState } from "react";

import { named } from "../desk.ts";
import { sceneOf, shotAt } from "../find.ts";
import type { Scene } from "../movie.ts";
import { useNotes } from "../notes.ts";
import { useMoment } from "../player.ts";
import { Stage } from "../stage.tsx";
import { CAMERA, type Dress, howOf, STAGE, useScene, useStudio } from "../studio.ts";
import { Take } from "../take.tsx";
import { Deeds, PeopleCard, PropsCard, ShotFacts, ShotsCard, TakesCard } from "./facts.tsx";

const styles = stylex.create({
  area: {
    position: "relative",
    display: "flex",
    gap: space.s8,
    flex: "1",
    marginInline: space.s8,
    marginBottom: space.s8,
  },
  above: { flexDirection: "column" },
  pane: {
    position: "relative",
    flex: "1 1 0",
    minHeight: 0,
    borderRadius: corner.row,
    overflow: "hidden",
  },
  /** The stage fills its pane. A picture of the film has its own edge. */
  whole: { backgroundColor: color.well, boxShadow: color.lift },
  person: { paddingInline: space.s12, paddingBottom: space.s8 },
});

/** The stage, or a finished take with the stage beside it. */
export const Viewport = (): ReactElement => {
  const { place, through, beside, movie } = useStudio();
  const area = useRef<HTMLDivElement>(null);
  const [above, stack] = useState(false);
  const now = useScene();
  const scene = place.kind === "take" ? (sceneOf(movie, place.scene) ?? now) : now;
  const film = place.kind === "take" ? scene.takes.find(({ name }) => name === place.id) : undefined;
  const [wide, high] = scene.scene.picture;
  useLayoutEffect(() => {
    const box = area.current;
    if (!box) return undefined;
    const sizes = new ResizeObserver(() => {
      // Two pictures stand the way that leaves them larger.
      const { clientWidth, clientHeight } = box;
      const across = Math.min(clientWidth / 2, (clientHeight * wide) / high);
      stack(Math.min(clientWidth, ((clientHeight / 2) * wide) / high) > across);
    });
    sizes.observe(box);
    return () => {
      sizes.disconnect();
    };
  }, [wide, high]);
  return (
    <div ref={area} {...stylex.props(styles.area, above && styles.above)}>
      {film && !beside ? undefined : (
        <Pane whole={!through && !film}>
          <Stage name={through || film ? CAMERA : STAGE} through={through || film !== undefined} double={!film} />
        </Pane>
      )}
      {film ? (
        <Pane>
          <Take key={film.file} scene={scene} name={film.name} file={film.file} />
        </Pane>
      ) : undefined}
    </div>
  );
};

const Pane = ({ whole = false, children }: { whole?: boolean; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.pane, whole && styles.whole)}>{children}</div>
);

/** Only where the page is published, because a note is a comment on it. */
const NoteButton = (): ReactElement | undefined => {
  const { notes } = useStudio();
  useNotes(notes);
  if (!notes.ready) return undefined;
  return (
    <IconButton
      icon="note"
      label="Note on a picture"
      hotkey="N"
      look="pill"
      pressed={notes.placing}
      onClick={() => {
        notes.toggle();
      }}
    />
  );
};

const VIEWS: readonly Segment<"orbit" | "camera">[] = [
  { value: "orbit", name: "Orbit", icon: "stage", tip: "Walk round the stage" },
  { value: "camera", name: "Camera", icon: "camera", tip: "What the film sees" },
];

const DRESSES: readonly Segment<Dress>[] = [
  { value: "detailed", name: "Detailed", icon: "person", tip: "People as they are, in the light of the film" },
  { value: "blobs", name: "Blobs", icon: "blob", tip: "What the video model is shown: a solid for each person" },
];

export const StageTools = (): ReactElement => {
  const { through, dress, second, captions, show } = useStudio();
  return (
    <Page.Tools
      end={
        <>
          <NoteButton />
          <IconButton
            icon="caption"
            label={captions ? "Hide the spoken lines" : "Show the spoken lines"}
            pressed={captions}
            onClick={() => {
              show({ captions: !captions });
            }}
          />
          <IconButton
            icon="float"
            label={second.on ? "Hide the second view" : "Show the second view"}
            hotkey="V"
            pressed={second.on}
            onClick={() => {
              show({ second: { ...second, on: !second.on } });
            }}
          />
        </>
      }
    >
      <Segments
        label="View"
        of={VIEWS}
        value={through ? "camera" : "orbit"}
        hotkey="C"
        onChange={(view) => {
          show({ through: view === "camera" });
        }}
      />
      <Segments
        label="How people are drawn"
        of={DRESSES}
        value={dress}
        hotkey="B"
        onChange={(next) => {
          show({ dress: next });
        }}
      />
    </Page.Tools>
  );
};

export const TakeTools = (): ReactElement => {
  const { beside, show } = useStudio();
  const stand = (next: boolean) => () => {
    show({ beside: next });
  };
  return (
    <Page.Tools end={<NoteButton />}>
      <Button icon="compare" pressed={beside} onClick={stand(true)}>
        Beside the stage
      </Button>
      <Button icon="take" pressed={!beside} onClick={stand(false)}>
        Alone
      </Button>
    </Page.Tools>
  );
};

/** The person that somebody clicked, and the shot that is showing. */
export const StageRail = (): ReactElement => {
  const { movie, player, chosen } = useStudio();
  const scene = useScene();
  const shot = useMoment(player, (time) => shotAt(scene, time));
  return (
    <>
      {chosen === undefined ? undefined : <Chosen id={chosen} scene={scene} />}
      <Card.Root title={named(shot.id)}>
        <ShotFacts scene={scene} shot={shot} />
      </Card.Root>
      <PeopleCard title="In this shot" of={[shot]} />
      <PropsCard title="Props" shots={[shot]} of={movie.props} />
      <ShotsCard scene={scene} />
      <TakesCard scene={scene} />
    </>
  );
};

const Chosen = ({ id, scene }: { id: string; scene: Scene }): ReactElement | undefined => {
  const { movie, show, open } = useStudio();
  const person = movie.cast.find((one) => one.id === id);
  if (!person) return undefined;
  const deeds = scene.shots.flatMap((shot) => shot.deeds.filter(({ who }) => who === person.name));
  return (
    <Card.Root
      title={person.name}
      end={
        <IconButton
          icon="close"
          label="Let go"
          hotkey="Esc"
          small
          onClick={() => {
            show({ chosen: undefined });
          }}
        />
      }
    >
      <div {...stylex.props(styles.person)}>
        <Text look="note">{person.looks.at(0)?.look.words}</Text>
      </div>
      <Card.Rows>
        <Deeds of={deeds} />
      </Card.Rows>
      <div {...stylex.props(styles.person)}>
        <Button
          small
          icon="arrow-right"
          onClick={(event) => {
            open({ kind: "person", id }, howOf(event));
          }}
        >
          {`Open ${person.name}`}
        </Button>
      </div>
    </Card.Root>
  );
};
