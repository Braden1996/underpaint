import { Button, Card, Icon, IconButton, Shelf, Switcher, Text, Window } from "@underpaint/design";
import { color, corner, leading, motion, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useRef } from "react";

import { Copy } from "../copy.tsx";
import { named, pictureOf, type Shot } from "../desk.ts";
import { keysOf, sceneOf, shotOf } from "../find.ts";
import { KeyPeek } from "../marks.tsx";
import type { Scene } from "../movie.ts";
import type { Film } from "../places.ts";
import { useMoment } from "../player.ts";
import { Playhead } from "../playhead.tsx";
import { useScrub } from "../scrub.ts";
import { SoundsCard } from "../sounds.tsx";
import { Stage } from "../stage.tsx";
import { useStretch, useStudio } from "../studio.ts";
import { Take } from "../take.tsx";
import { Clock, Plays } from "../transport.tsx";
import { useNarrow } from "../width.ts";
import { Deeds, DirectingNotes, SceneFacts, ShotFacts } from "./facts.tsx";
import { SettingCard } from "./setting.tsx";
import { SeenCard, ShotsCard } from "./seen.tsx";
import { KeyTile } from "./tiles.tsx";

const styles = stylex.create({
  screens: { display: "flex", gap: space.s8, height: "100%" },
  one: { flex: "1 1 0", minWidth: 0, borderRadius: corner.row, overflow: "hidden" },
  /** The stage fills its pane. A picture of the film has its own edge. */
  whole: { backgroundColor: color.well },
  line: { display: "flex", alignItems: "center", height: "44px" },
  side: { display: "flex", alignItems: "center", gap: space.s8, flex: "1 1 0", minWidth: 0, overflow: "hidden" },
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
  ghost: {
    position: "absolute",
    top: 0,
    bottom: 0,
    left: 0,
    width: "1px",
    backgroundColor: { default: color.faint, ":is([data-on-key])": color.key },
    opacity: 0,
    pointerEvents: "none",
  },
  /** On a shelf the pictures stand beside each other, one in each column. */
  keys: {
    display: "grid",
    gridAutoFlow: "column",
    gridAutoColumns: "minmax(0, 1fr)",
    alignContent: "start",
    gap: space.s8,
    paddingInline: space.s8,
  },
  words: { paddingInline: space.s12 },
  room: { height: "174px", marginInline: space.s8, borderRadius: corner.small, objectFit: "cover" },
});

/** The most key frames that a shelf shows of a long scene before the rest is a step away on the line of the film. */
const MANY = 24;

/** The tabs, the picture, the clock and the facts of a scene, a shot or a take. */
export const FilmWindow = ({ place }: { place: Film }): ReactElement | undefined => {
  const { movie, look, beside, show, send } = useStudio();
  const scene = sceneOf(movie, place.scene);
  if (!scene) return undefined;
  const shot = place.kind === "shot" ? shotOf(scene, place.id) : undefined;
  const take = place.kind === "take" ? scene.takes.find(({ name }) => name === place.id) : undefined;
  const [wide, high] = scene.scene.picture;
  return (
    <>
      {scene.takes.length === 0 ? undefined : (
        <Window.Tabs
          end={
            take ? (
              <IconButton
                icon="compare"
                label={beside ? "Show the take alone" : "Put the stage beside it"}
                pressed={beside}
                onClick={() => {
                  show({ beside: !beside });
                }}
              />
            ) : undefined
          }
        >
          <Switcher
            label="What plays"
            of={[
              { value: "", name: "Stage", icon: "stage" },
              ...scene.takes.map(({ name }) => ({ value: name, name, icon: "take" as const })),
            ]}
            value={take?.name ?? ""}
            onChange={(id) => {
              const film = { kind: "scene", scene: scene.script } as const;
              send({ type: "turn", place: id === "" ? film : { ...film, kind: "take", id }, keeps: true });
            }}
          />
        </Window.Tabs>
      )}
      <Window.Screen shape={wide / high}>
        <div {...stylex.props(styles.screens)}>
          {take && !beside ? undefined : (
            <div {...stylex.props(styles.one, look !== "camera" && styles.whole)}>
              <Stage look={look} double={!take} />
            </div>
          )}
          {take ? (
            <div {...stylex.props(styles.one)}>
              <Take key={take.file} scene={scene} file={take.file} />
            </div>
          ) : undefined}
        </div>
      </Window.Screen>
      <Window.Bar>
        <Scrub scene={scene} />
        <div {...stylex.props(styles.line)}>
          <div {...stylex.props(styles.side)}>
            <Clock />
          </div>
          <Plays />
          <div {...stylex.props(styles.side)} />
        </div>
      </Window.Bar>
      <Facts scene={scene} shot={shot} />
    </>
  );
};

/** The name of a shot, with the way up to its scene before it. */
export const FilmName = ({ place }: { place: Film }): ReactElement => {
  const { movie, send } = useStudio();
  const scene = sceneOf(movie, place.scene);
  const name = scene ? `${scene.number}. ${scene.name}` : place.scene;
  if (place.kind !== "shot") {
    return (
      <Text as="h2" look="strong" cut>
        {name}
      </Text>
    );
  }
  return (
    <>
      <Button
        look="plain"
        small
        onClick={() => {
          send({ type: "turn", place: { kind: "scene", scene: place.scene } });
        }}
      >
        {name}
      </Button>
      <Icon name="forward" size={14} />
      <Text as="h2" look="strong" cut>
        {named(place.id)}
      </Text>
    </>
  );
};

/** What there is to know, beside each other: the numbers, who is there, what happens, and the pictures. */
const Facts = ({ scene, shot }: { scene: Scene; shot: Shot | undefined }): ReactElement => {
  const shots = shot ? [shot] : scene.shots;
  const deeds = shots.flatMap((one) => one.deeds);
  const keys = shots.flatMap((one) => keysOf(scene, one.id));
  const some = keys.slice(0, MANY);
  const room = shot && pictureOf(scene, shot.id);
  return (
    <Shelf.Root label="What there is to know">
      <Card.Root title="Properties" span={2}>
        {shot ? <ShotFacts scene={scene} shot={shot} /> : <SceneFacts scene={scene} />}
      </Card.Root>
      <DirectingNotes scene={scene} shot={shot} />
      {shot || scene.own === "" ? undefined : (
        <Card.Root title="What happens">
          <div {...stylex.props(styles.words)}>
            <Text lines={9}>{scene.own}</Text>
          </div>
        </Card.Root>
      )}
      {shot ? undefined : <SettingCard scene={scene} />}
      <SeenCard title={shot ? "In this shot" : "In this scene"} of={shots} />
      {deeds.length === 0 ? undefined : (
        <Card.Root title="Action" span={Shelf.across(deeds.length)}>
          <Card.Rows>
            <Deeds of={deeds} whose />
          </Card.Rows>
        </Card.Root>
      )}
      <SoundsCard scene={scene} of={shots} />
      <Card.Root title={`Key frames ${keys.length}`} span={some.length}>
        <div {...stylex.props(styles.keys)}>
          {some.map((at) => (
            <KeyTile key={at} scene={scene} at={at} />
          ))}
        </div>
      </Card.Root>
      <ShotsCard scene={scene} />
      {room === undefined ? undefined : (
        <Card.Root title="The empty room">
          <img src={room} alt={`The room from the camera of ${named(shot?.id ?? "")}`} {...stylex.props(styles.room)} />
        </Card.Root>
      )}
      {shot ? undefined : (
        <Card.Root title="Words for the video model" span={2} end={<Copy text={scene.prompt} />}>
          <div {...stylex.props(styles.words)}>
            <Text look="note" lines={12}>
              {scene.prompt}
            </Text>
          </div>
        </Card.Root>
      )}
    </Shelf.Root>
  );
};

/** The seconds of the film from edge to edge, with its shots and its key frames. A drag moves the clock. */
const Scrub = ({ scene }: { scene: Scene }): ReactElement => {
  const { player, seek } = useStudio();
  const narrow = useNarrow();
  const stretch = useStretch();
  const [from, to] = stretch;
  const strip = useRef<HTMLDivElement>(null);
  const { ghost, ...listens } = useScrub(strip, stretch);
  const now = useMoment(player, (time) => scene.shots.findIndex((shot) => time < shot.end));
  const shots = scene.shots.filter(({ start, end }) => start < to - 0.01 && end > from + 0.01);
  return (
    <div ref={strip} {...listens} {...stylex.props(styles.strip)}>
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
      {[...scene.keys.entries()].map(([at, key]) =>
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
      <div ref={ghost} {...stylex.props(styles.ghost)} />
      <Playhead from={from} to={to} />
    </div>
  );
};
