import { Button, Card, IconButton, Page, Row, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useLayoutEffect, useRef, useState } from "react";

import { named, shotAt } from "../desk.ts";
import { useNotes } from "../notes.ts";
import { useMoment } from "../player.ts";
import { Stage } from "../stage.tsx";
import { seenIn } from "../states.ts";
import { CAMERA, howOf, STAGE, useStudio } from "../studio.ts";
import { Take } from "../take.tsx";
import { CastCard, Deeds, ShotFacts, shotOf, TakesCard } from "./facts.tsx";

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
  const { place, through, beside, desk } = useStudio();
  const area = useRef<HTMLDivElement>(null);
  const [above, stack] = useState(false);
  const film = place.kind === "take" ? desk.takes.find(({ name }) => name === place.id) : undefined;
  const [wide, high] = desk.scene.picture;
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
          <Stage name={through || film ? CAMERA : STAGE} through={through || film !== undefined} />
        </Pane>
      )}
      {film ? (
        <Pane>
          <Take key={film.file} name={film.name} file={film.file} />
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

export const StageTools = (): ReactElement => {
  const { through, show } = useStudio();
  const from = (camera: boolean) => () => {
    show({ through: camera });
  };
  return (
    <Page.Tools end={<NoteButton />}>
      <Button icon="stage" pressed={!through} onClick={from(false)}>
        Orbit
      </Button>
      <Button icon="camera" pressed={through} onClick={from(true)}>
        Camera
      </Button>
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

/** The person that somebody clicked, and the shot that is playing. */
export const StageRail = (): ReactElement | undefined => {
  const { desk, player, chosen } = useStudio();
  const now = useMoment(player, (time) => shotAt(desk, time).id);
  const shot = shotOf(desk, now);
  if (!shot) return undefined;
  return (
    <>
      {chosen === undefined ? undefined : <Chosen id={chosen} />}
      <Card.Root title={named(now)}>
        <ShotFacts shot={shot} />
      </Card.Root>
      <CastCard title="In this shot" of={seenIn(desk, now)} />
      <TakesCard />
    </>
  );
};

const Chosen = ({ id }: { id: string }): ReactElement => {
  const { desk, show, open } = useStudio();
  const deeds = desk.shots.flatMap((shot) => shot.deeds.filter(({ who }) => who === named(id)));
  return (
    <Card.Root
      title={named(id)}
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
        <Text look="note">{desk.scene.cast.find((one) => one.id === id)?.look}</Text>
      </div>
      <Card.Rows>
        <Deeds of={deeds} />
        <Row.Root>
          <Row.Lead icon="arrow-right" />
          <Row.Title
            onClick={(event) => {
              open({ kind: "person", id }, howOf(event));
            }}
          >
            {`Open ${named(id)}`}
          </Row.Title>
        </Row.Root>
      </Card.Rows>
    </Card.Root>
  );
};
