import { Button, Card, Cinema as Window, Icon, IconButton, Steps, Switcher, Text } from "@underpaint/design";
import { color, corner, leading, motion, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, useEffect, useMemo, useRef, useState } from "react";

import { named } from "../desk.ts";
import { keysOf, sceneOf, shotOf } from "../find.ts";
import { things } from "../kinds.ts";
import { KeyPeek } from "../marks.tsx";
import type { Scene } from "../movie.ts";
import { alike, isSame } from "../places.ts";
import { useMoment } from "../player.ts";
import { Playhead } from "../playhead.tsx";
import { Stage } from "../stage.tsx";
import { howOf, type Showing, StudioContext, turn, useStretch, useStudio } from "../studio.ts";
import { SoundsCard } from "../sounds.tsx";
import { Take } from "../take.tsx";
import { Clock, Plays } from "../transport.tsx";
import { useNarrow } from "../width.ts";
import { Deeds, SceneFacts, ShotFacts } from "./facts.tsx";
import { SeenCard, ShotsCard } from "./seen.tsx";
import { KeyTiles } from "./tiles.tsx";

const styles = stylex.create({
  line: { display: "flex", alignItems: "center", height: "44px" },
  side: { display: "flex", alignItems: "center", gap: space.s8, flex: "1 1 0", minWidth: 0, overflow: "hidden" },
  end: { justifyContent: "flex-end" },
  strip: {
    position: "relative",
    display: "flex",
    gap: "2px",
    height: "42px",
    cursor: "ew-resize",
    touchAction: "none",
  },
  part: (share: number) => ({
    position: "relative",
    flex: `${share} ${share} 0`,
    display: "flex",
    alignItems: "center",
    height: "18px",
    marginTop: "6px",
    paddingInline: space.s6,
    borderRadius: corner.small,
    overflow: "hidden",
    fontSize: size.note,
    lineHeight: leading.note,
    fontWeight: 500,
    whiteSpace: "nowrap",
    color: color.quiet,
    backgroundColor: color.chosen,
    transitionProperty: "color",
    transitionDuration: motion.leave,
  }),
  now: { color: color.ink },
  key: (share: number) => ({
    position: "absolute",
    top: "25px",
    left: `${share * 100}%`,
    display: "grid",
    placeItems: "center",
    width: "16px",
    height: "16px",
    translate: "-50% 0",
    color: color.key,
    outlineColor: color.accent,
  }),
  keys: { paddingInline: space.s8, paddingBottom: space.s8 },
  own: { paddingInline: space.s12, paddingBottom: space.s12 },
});

/**
 * A scene or a shot in a window over the desk: it plays at once, and what there is to know about it stands underneath.
 * Whoever closes it is where they were.
 */
export const Cinema = (): ReactElement => {
  const studio = useStudio();
  const { cinema, player, show, scope } = studio;
  // What it showed stays in it while it closes.
  const [last, keep] = useState(cinema);
  if (cinema && cinema !== last) keep(cinema);
  const showing = cinema ?? last;
  const inside = useMemo(
    () =>
      showing && {
        ...studio,
        cinema: showing,
        scope: cinema ? showing.place.kind : scope,
        through: true,
        chosen: undefined,
        isAbove: true,
      },
    [studio, showing, cinema, scope],
  );
  return (
    <Window.Root
      open={cinema !== undefined}
      label={showing ? things[showing.place.kind].name : ""}
      onClose={() => {
        player.pause();
        show({ cinema: undefined });
      }}
    >
      {inside ? (
        <StudioContext value={inside}>
          <Film of={inside.cinema} />
        </StudioContext>
      ) : undefined}
    </Window.Root>
  );
};

const Film = ({ of }: { of: Showing }): ReactElement | undefined => {
  const studio = useStudio();
  const { movie, player, show, open } = studio;
  const { place, at } = of;
  const [file, choose] = useState("");
  const scene = sceneOf(movie, place.scene);
  const shot = place.kind === "shot" ? shotOf(scene, place.id) : undefined;
  const start = (shot ?? scene)?.start;
  const second = at ?? start;
  useEffect(() => {
    if (second === undefined) return;
    player.pause();
    player.seek(second);
    if (at === undefined) player.toggle();
    // Every press is a new one, also on the same shot.
  }, [player, of]);
  if (!scene) return undefined;
  const row = alike(movie, place);
  const [wide, high] = scene.scene.picture;
  const take = scene.takes.find((one) => one.file === file);
  return (
    <>
      <Window.Head
        end={
          <>
            <Steps
              of={things[place.kind].name}
              at={row.findIndex((one) => isSame(one, place)) + 1}
              count={row.length}
              hotkeys={["K", "J"]}
              onStep={(way) => {
                turn(studio, way);
              }}
            />
            <IconButton
              icon="arrow-right"
              label="Open its page"
              onClick={(event) => {
                open(place, howOf(event));
              }}
            />
            <IconButton
              icon="close"
              label="Close"
              hotkey="Esc"
              onClick={() => {
                player.pause();
                show({ cinema: undefined });
              }}
            />
          </>
        }
      >
        {shot ? (
          <>
            <Button
              look="plain"
              small
              onClick={() => {
                show({ cinema: { place: { kind: "scene", scene: scene.script } } });
              }}
            >
              {`${scene.number}. ${scene.name}`}
            </Button>
            <Icon name="forward" size={14} />
          </>
        ) : undefined}
        <Text as="h2" look="strong" cut>
          {shot ? named(shot.id) : `${scene.number}. ${scene.name}`}
        </Text>
      </Window.Head>
      <Window.Screen shape={wide / high}>
        {take ? <Take key={take.file} scene={scene} file={take.file} /> : <Stage through />}
      </Window.Screen>
      <Window.Bar>
        <Scrub scene={scene} />
        <div {...stylex.props(styles.line)}>
          <div {...stylex.props(styles.side)}>
            <Clock />
          </div>
          <Plays />
          <div {...stylex.props(styles.side, styles.end)}>
            {scene.takes.length === 0 ? undefined : (
              <Switcher
                label="What plays"
                of={[
                  { value: "", name: "Stage", icon: "stage" },
                  ...scene.takes.map((one) => ({ value: one.file, name: one.name, icon: "take" as const })),
                ]}
                value={file}
                onChange={choose}
              />
            )}
          </div>
        </div>
      </Window.Bar>
      <Window.Facts>
        <Facts scene={scene} place={place} />
      </Window.Facts>
    </>
  );
};

/** What there is to know, beside each other: the numbers, who is there, what happens, and the pictures. */
const Facts = ({ scene, place }: { scene: Scene; place: Showing["place"] }): ReactElement => {
  const shot = place.kind === "shot" ? shotOf(scene, place.id) : undefined;
  const shots = shot ? [shot] : scene.shots;
  const deeds = shots.flatMap((one) => one.deeds);
  const keys = shots.flatMap((one) => keysOf(scene, one.id));
  return (
    <>
      <Card.Root title="Properties">
        {shot ? <ShotFacts scene={scene} shot={shot} /> : <SceneFacts scene={scene} />}
        {shot || scene.own === "" ? undefined : (
          <div {...stylex.props(styles.own)}>
            <Text look="note">{scene.own}</Text>
          </div>
        )}
      </Card.Root>
      <SeenCard title={shot ? "In this shot" : "In this scene"} of={shots} />
      {deeds.length === 0 ? undefined : (
        <Card.Root title="Action">
          <Card.Rows>
            <Deeds of={deeds} whose />
          </Card.Rows>
        </Card.Root>
      )}
      <SoundsCard scene={scene} of={shots} />
      <ShotsCard scene={scene} />
      <Window.Wide>
        <Card.Root title={`Key frames ${keys.length}`}>
          <div {...stylex.props(styles.keys)}>
            <KeyTiles scene={scene} of={keys} />
          </div>
        </Card.Root>
      </Window.Wide>
    </>
  );
};

/** The seconds of the film from edge to edge, with its shots and its key frames. A drag moves the clock. */
const Scrub = ({ scene }: { scene: Scene }): ReactElement => {
  const { player, seek } = useStudio();
  const narrow = useNarrow();
  const [from, to] = useStretch();
  const strip = useRef<HTMLDivElement>(null);
  const now = useMoment(player, (time) => scene.shots.findIndex((shot) => time < shot.end));
  const go = (event: PointerEvent): void => {
    const box = strip.current?.getBoundingClientRect();
    if (box) seek(from + Math.min(1, Math.max(0, (event.clientX - box.left) / box.width)) * (to - from - 0.002));
  };
  const shots = scene.shots.filter(({ start, end }) => start < to - 0.01 && end > from + 0.01);
  return (
    <div
      ref={strip}
      onPointerDown={(event) => {
        if ((event.target as Element).closest("button")) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        go(event);
      }}
      onPointerMove={(event) => {
        if (event.currentTarget.hasPointerCapture(event.pointerId)) go(event);
      }}
      {...stylex.props(styles.strip)}
    >
      {shots.map((shot) => (
        <span
          key={shot.id}
          {...stylex.props(
            styles.part((shot.end - shot.start) / (to - from)),
            shots.length > 1 && scene.shots.at(now) === shot && styles.now,
          )}
        >
          {shots.length > 1 && !narrow ? named(shot.id) : undefined}
        </span>
      ))}
      {scene.keys.map((key, at) =>
        key.film < from || key.film >= to ? undefined : (
          <KeyPeek key={`${at} ${key.film}`} scene={scene} at={at}>
            <button
              type="button"
              aria-label={key.why}
              onClick={() => {
                seek(key.film);
              }}
              {...stylex.props(styles.key((key.film - from) / (to - from)))}
            >
              <Icon name={key.paint ? "diamond" : "diamond-open"} size={10} />
            </button>
          </KeyPeek>
        ),
      )}
      <Playhead from={from} to={to} />
    </div>
  );
};
