import { Avatar, Button, Icon, Popover, Text } from "@underpaint/design";
import { color, corner, leading, media, motion, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useMemo, useState } from "react";

import { clock, named, type Shot, short } from "./desk.ts";
import { crafts } from "./kinds.ts";
import { lay, type Laid } from "./lanes.ts";
import { KeyCard, KeyMark, KeyPeek, Speaking } from "./marks.tsx";
import { keysOf } from "./find.ts";
import { type Character, type Frame, linesOf, type Scene } from "./movie.ts";
import { names } from "./names.stylex.ts";
import { type Stretch, useMoment } from "./player.ts";
import { howOf, isAt, useStudio } from "./studio.ts";
import { useNarrow } from "./width.ts";

const LANE = 24;
/** Seconds across the window from which on single deeds are too thin to read. */
const LONG = 45;

/** What every track needs: the stretch of the movie that it shows. */
interface TrackProps {
  of: Stretch;
}

const shareIn = ([from, to]: Stretch, time: number): number => (time - from) / (to - from);
const wideIn = ([from, to]: Stretch, seconds: number): number => seconds / (to - from);
const isIn = ([from, to]: Stretch, start: number, end = start): boolean => start < to && end >= from;

const styles = stylex.create({
  track: {
    position: "relative",
    display: "flex",
    borderBottomWidth: "1px",
    borderBottomStyle: "solid",
    borderBottomColor: color.line,
  },
  name: {
    position: "sticky",
    left: 0,
    zIndex: 5,
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    flex: "none",
    width: names.width,
    paddingInline: space.s12,
    backgroundColor: color.sheet,
    borderRightWidth: "1px",
    borderRightStyle: "solid",
    borderRightColor: color.line,
    fontSize: size.text,
    lineHeight: leading.text,
    color: { default: color.body, ":is(button):hover": color.ink },
    outlineOffset: "-2px",
    outlineColor: color.accent,
  },
  chosen: { color: color.ink },
  lane: { position: "relative", flex: "1", marginLeft: space.s6, marginRight: space.s12 },
  ruler: { position: "sticky", top: 0, zIndex: 3, height: "24px", backgroundColor: color.sheet },
  /** Lies over the names that go up under the ruler. */
  corner: {
    position: "sticky",
    top: 0,
    left: 0,
    zIndex: 6,
    display: "block",
    width: names.width,
    height: "24px",
    marginBottom: "-24px",
    backgroundColor: color.sheet,
    borderRightWidth: "1px",
    borderRightStyle: "solid",
    borderRightColor: color.line,
    borderBottomWidth: "1px",
    borderBottomStyle: "solid",
    borderBottomColor: color.line,
  },
  at: (share: number) => ({ left: `${share * 100}%` }),
  wide: (share: number) => ({ width: `calc(${share * 100}% - 2px)` }),
  high: (height: number) => ({ height: `${height}px` }),
  down: (top: number) => ({ top: `${top}px` }),
  tick: { position: "absolute", bottom: 0, width: "1px", height: "4px", backgroundColor: color.edge },
  second: { height: "8px" },
  number: {
    position: "absolute",
    top: "4px",
    paddingLeft: space.s4,
    fontVariantNumeric: "tabular-nums",
    fontSize: size.note,
    lineHeight: leading.note,
    color: color.faint,
  },
  clip: {
    position: "absolute",
    top: space.s4,
    bottom: space.s4,
    display: "flex",
    overflow: "hidden",
    borderRadius: corner.row,
    backgroundColor: color.well,
    borderWidth: "1px",
    borderStyle: "solid",
    borderColor: { default: color.edge, ":hover": color.quiet },
    outlineColor: color.accent,
  },
  playing: { borderColor: { default: color.ink, ":hover": color.ink } },
  frame: { flex: "1 1 0", width: 0, height: "100%", objectFit: "cover", opacity: 0.6 },
  title: {
    position: "absolute",
    left: space.s8,
    bottom: space.s6,
    maxWidth: "calc(100% - 16px)",
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    color: "#fff",
    fontSize: size.note,
    lineHeight: leading.note,
    fontWeight: 600,
    textShadow: "0 0 6px rgb(0 0 0 / 0.9)",
  },
  key: {
    position: "absolute",
    top: "50%",
    display: "grid",
    placeItems: "center",
    height: "24px",
    translate: "-50% -50%",
    color: color.key,
    opacity: { default: 0.85, ":hover": 1 },
    scale: { default: "1", ":hover": "1.2" },
    transitionProperty: "scale, opacity",
    transitionDuration: motion.leave,
    borderRadius: corner.small,
    outlineColor: color.accent,
  },
  /** The mark may be wider than its button. The press belongs to whichever button lies there. */
  through: { display: "grid", pointerEvents: "none" },
  /** Two that stand close share the room between them, so that each can be pressed. */
  apart: (share: number) => ({ width: `clamp(6px, ${share * 100}%, 24px)` }),
  note: { width: "24px", color: color.body },
  bright: { opacity: 1, scale: { default: "1.35", ":hover": "1.35" } },
  foot: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    paddingTop: space.s8,
    paddingLeft: space.s4,
  },
  scene: {
    paddingInline: { default: space.s6, [media.phone]: "1px" },
    backgroundColor: { default: color.fill, ":hover": color.fillOver },
    color: { default: color.quiet, ":hover": color.ink },
    fontVariantNumeric: "tabular-nums",
  },
  sceneNow: { color: { default: color.ink, ":hover": color.ink }, backgroundColor: color.fillOver },
  /** In the picture. */
  sight: { position: "absolute", bottom: "2px", height: "3px", borderRadius: corner.round },
  long: { bottom: "10px", height: "14px", borderRadius: corner.small },
  exactly: (share: number) => ({ width: `max(2px, ${share * 100}%)` }),
  said: { position: "absolute", bottom: "8px", height: "18px", borderRadius: "3px", outlineColor: color.accent },
  voice: (hue: number) => ({ backgroundColor: `oklch(${color.personInk} ${hue})` }),
  speech: (hue: number) => ({
    backgroundColor: `oklch(${color.personInk} ${hue} / 0.28)`,
    color: `oklch(${color.personInk} ${hue})`,
    fontWeight: 600,
  }),
  does: { overflow: "hidden", textOverflow: "ellipsis" },
  deed: (hue: number) => ({
    backgroundColor: `oklch(${color.personFill} ${hue} / 0.6)`,
    color: `oklch(${color.personInk} ${hue})`,
  }),
  lit: (hue: number) => ({
    backgroundColor: `oklch(${color.personFill} ${hue})`,
    boxShadow: `inset 0 0 0 1px oklch(${color.personInk} ${hue} / 0.6)`,
  }),
  block: {
    position: "absolute",
    display: "flex",
    alignItems: "center",
    gap: space.s4,
    height: "20px",
    paddingInline: space.s6,
    fontWeight: 500,
    borderRadius: corner.small,
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    fontSize: size.note,
    lineHeight: "20px",
    outlineColor: color.accent,
  },
  moment: { backgroundColor: "transparent", boxShadow: "inset 2px 0 0 currentColor" },
});

const Track = ({ name, height, children }: { name: ReactNode; height: number; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.track)}>
    {name}
    <div {...stylex.props(styles.lane, styles.high(height))}>{children}</div>
  </div>
);

const gap = (one?: Frame, other?: Frame): number =>
  one && other ? Math.abs(other.key.film - one.key.film) : Number.POSITIVE_INFINITY;

/** Seconds between two numbers, so that they never touch. */
const stepOf = (long: number, zoom: number): number =>
  [0.5, 1, 2, 5, 10, 15, 30].find((step) => long / zoom / step <= 14) ?? 60;

export const Ruler = ({ of, zoom }: TrackProps & { zoom: number }): ReactElement => {
  const long = of[1] - of[0];
  const step = stepOf(long, useNarrow() ? zoom / 3 : zoom);
  const ticks = Array.from({ length: Math.floor((long / step) * 5) + 1 }, (_, index) => index);
  return (
    <>
      <span {...stylex.props(styles.corner)} />
      <div {...stylex.props(styles.track, styles.ruler)}>
        <span {...stylex.props(styles.name)} />
        <div {...stylex.props(styles.lane)}>
          {ticks.map((tick) => {
            const time = (tick * step) / 5;
            const whole = tick % 5 === 0;
            return (
              <span key={tick}>
                <i {...stylex.props(styles.tick, whole && styles.second, styles.at(time / long))} />
                {whole && time < long - step * 0.4 ? (
                  <span {...stylex.props(styles.number, styles.at(time / long))}>
                    {long > 60 ? short(time) : Number(time.toFixed(1))}
                  </span>
                ) : undefined}
              </span>
            );
          })}
        </div>
      </div>
    </>
  );
};

/** The scenes, over the whole movie. */
export const Scenes = ({ of, zoom }: TrackProps & { zoom: number }): ReactElement => {
  const { movie } = useStudio();
  return (
    <Track height={28} name={<span {...stylex.props(styles.name)}>Scenes</span>}>
      {movie.scenes.map((scene) => (
        <SceneBlock key={scene.script} scene={scene} of={of} zoom={zoom} />
      ))}
    </Track>
  );
};

const SceneBlock = ({ scene, of, zoom }: TrackProps & { scene: Scene; zoom: number }): ReactElement => {
  const { player, open } = useStudio();
  const now = useMoment(player, (time) => time >= scene.start && time < scene.end);
  const wide = wideIn(of, scene.end - scene.start);
  const narrow = useNarrow();
  return (
    <button
      type="button"
      title={`${scene.number}. ${scene.name}`}
      onClick={(event) => {
        open({ kind: "scene", scene: scene.script }, howOf(event));
      }}
      {...stylex.props(
        styles.block,
        styles.scene,
        styles.at(shareIn(of, scene.start)),
        styles.wide(wide),
        styles.down(4),
        now && styles.sceneNow,
      )}
    >
      <span {...stylex.props(styles.does)}>
        {wide * zoom > (narrow ? 0.2 : 0.045) ? `${scene.number} ${scene.name}` : scene.number}
      </span>
    </button>
  );
};

export const Shots = ({ of, zoom }: TrackProps & { zoom: number }): ReactElement => {
  const { movie } = useStudio();
  return (
    <Track height={52} name={<span {...stylex.props(styles.name)}>Shots</span>}>
      {movie.scenes.flatMap((scene) =>
        scene.shots
          .filter(({ start, end }) => isIn(of, start, end - 0.01))
          .map((shot) => <Clip key={`${scene.script} ${shot.id}`} scene={scene} shot={shot} of={of} zoom={zoom} />),
      )}
    </Track>
  );
};

const Clip = ({ scene, shot, of, zoom }: TrackProps & { scene: Scene; shot: Shot; zoom: number }): ReactElement => {
  const { player, open } = useStudio();
  const now = useMoment(player, (time) => time >= shot.start && time < shot.end);
  const wide = wideIn(of, shot.end - shot.start);
  // About one picture for each tenth of the window: the key frame before it, as a film strip shows it.
  const count = Math.max(1, Math.round(wide * zoom * 10));
  const keys = keysOf(scene, shot.id);
  const stills = Array.from({ length: count }, (_, index) => {
    const time = shot.start + ((index + 0.5) / count) * (shot.end - shot.start);
    return keys.findLast((at) => (scene.keys.at(at)?.film ?? 0) <= time) ?? keys.at(0) ?? 0;
  });
  return (
    <button
      type="button"
      title={named(shot.id)}
      onClick={(event) => {
        open({ kind: "shot", scene: scene.script, id: shot.id }, howOf(event));
      }}
      {...stylex.props(styles.clip, styles.at(shareIn(of, shot.start)), styles.wide(wide), now && styles.playing)}
    >
      {stills.map((at, index) => (
        <img
          key={`${index} ${at}`}
          src={scene.thumbs.at(at)}
          alt=""
          draggable={false}
          {...stylex.props(styles.frame)}
        />
      ))}
      {wide * zoom > 0.03 ? <span {...stylex.props(styles.title)}>{named(shot.id)}</span> : undefined}
    </button>
  );
};

export const Keys = ({ of }: TrackProps): ReactElement => {
  const { movie } = useStudio();
  const frames = movie.frames.filter(({ key }) => isIn(of, key.film));
  return (
    <Track height={30} name={<span {...stylex.props(styles.name)}>Key frames</span>}>
      {frames.map((frame, index) => (
        <KeyPoint
          key={`${frame.scene.script} ${frame.at}`}
          frame={frame}
          of={of}
          room={Math.min(gap(frame, frames.at(index + 1)), gap(index > 0 ? frames.at(index - 1) : undefined, frame))}
        />
      ))}
    </Track>
  );
};

/** The first press moves the clock to the key frame. A press on the one where the clock stands says more about it. */
const KeyPoint = ({ frame, of, room }: TrackProps & { frame: Frame; room: number }): ReactElement => {
  const { player, seek, open } = useStudio();
  const narrow = useNarrow();
  const [told, tell] = useState(false);
  const { scene, at, key } = frame;
  const now = useMoment(player, (time) => isAt(time, key.film));
  const press = (
    <button
      type="button"
      aria-label={`Key frame at ${clock(key.film)}: ${key.why}`}
      onClick={() => {
        if (now) tell(!told);
        else seek(key.film);
      }}
      {...stylex.props(
        styles.key,
        styles.at(shareIn(of, key.film)),
        styles.apart(Math.min(1, wideIn(of, room))),
        now && styles.bright,
      )}
    >
      <span {...stylex.props(styles.through)}>
        <KeyMark of={key} size={narrow ? 10 : 16} />
      </span>
    </button>
  );
  return (
    <Popover.Root open={told} onOpenChange={tell}>
      <KeyPeek scene={scene} at={at} off={told}>
        <Popover.Trigger>{press}</Popover.Trigger>
      </KeyPeek>
      <Popover.Content>
        <KeyCard scene={scene} at={at} />
        <div {...stylex.props(styles.foot)}>
          <Text as="span" look="time">
            {clock(key.film)}
          </Text>
          <Button
            small
            icon="arrow-right"
            onClick={(event) => {
              open({ kind: "key", scene: scene.script, at }, howOf(event));
            }}
          >
            Open the key frame
          </Button>
        </div>
      </Popover.Content>
    </Popover.Root>
  );
};

/** Where somebody wrote something, once anybody has. */
export const NoteTrack = ({ of }: TrackProps): ReactElement | undefined => {
  const { notes } = useStudio();
  const there = notes.list.filter(({ spot }) => isIn(of, spot.time));
  if (there.length === 0) return undefined;
  return (
    <Track height={30} name={<span {...stylex.props(styles.name)}>Notes</span>}>
      {there.map((note) => (
        <button
          key={note.id}
          type="button"
          aria-label={`Note on ${note.spot.view} at ${clock(note.spot.time)}`}
          onClick={() => {
            void notes.open(note);
          }}
          {...stylex.props(styles.key, styles.note, styles.at(shareIn(of, note.spot.time)))}
        >
          <Icon name="note" />
        </button>
      ))}
    </Track>
  );
};

interface PersonProps extends TrackProps {
  person: Character;
  zoom: number;
}

/** When somebody is in the picture, and what they do. Over a long stretch only what they say. */
export const PersonTrack = ({ person, of, zoom }: PersonProps): ReactElement => {
  const { movie, chosen: picked, open } = useStudio();
  const [from, to] = of;
  const isLong = (to - from) / zoom > LONG;
  const laid = useMemo(() => {
    if (isLong) return [];
    const shots = movie.scenes.flatMap(({ shots: all }) => all).filter(({ start, end }) => start < to && end > from);
    return lay(
      shots.flatMap((shot) => shot.deeds.filter(({ who }) => who === person.name)),
      to,
    );
  }, [movie, person.name, from, to, isLong]);
  const lanes = Math.max(1, ...laid.map(({ lane }) => lane + 1));
  const chosen = picked === person.id;
  return (
    <Track
      height={lanes * LANE + 10}
      name={
        <button
          type="button"
          onClick={(event) => {
            open({ kind: "person", id: person.id }, howOf(event));
          }}
          {...stylex.props(styles.name, chosen && styles.chosen)}
        >
          <Avatar {...person} />
          <Text as="span" look={chosen ? "strong" : "body"} cut>
            {person.name}
          </Text>
          <Speaking of={person} />
        </button>
      }
    >
      {person.sights
        .filter(({ start, end }) => isIn(of, start, end))
        .map(({ start, end }) => (
          <i
            key={start}
            {...stylex.props(
              styles.sight,
              isLong && styles.long,
              styles.at(shareIn(of, start)),
              styles.exactly(wideIn(of, end - start)),
              styles.deed(person.hue),
            )}
          />
        ))}
      {isLong ? <Lines person={person} of={of} /> : undefined}
      {laid.map((one) => (
        <Block key={`${one.deed.start} ${one.deed.does}`} {...one} person={person} of={of} />
      ))}
    </Track>
  );
};

/** What somebody says, over a long stretch. */
const Lines = ({ person, of }: TrackProps & { person: Character }): ReactElement => {
  const { movie, seek } = useStudio();
  const lines = movie.scenes.flatMap(({ shots }) => shots.flatMap((shot) => linesOf(shot, person.name)));
  return (
    <>
      {lines.map(({ start, end, line }) => (
        <button
          key={start}
          type="button"
          title={`${person.name}: “${line}”`}
          onClick={() => {
            seek(start);
          }}
          {...stylex.props(
            styles.said,
            styles.at(shareIn(of, start)),
            styles.exactly(wideIn(of, end - start)),
            styles.voice(person.hue),
          )}
        />
      ))}
    </>
  );
};

const Block = ({ deed, lane, room, person, of }: Laid & TrackProps & { person: Character }): ReactElement => {
  const { player, seek } = useStudio();
  const now = useMoment(player, (time) => time >= deed.start - 0.02 && time < (deed.end ?? deed.start + 0.4));
  const says = deed.line !== undefined;
  return (
    <button
      type="button"
      title={`${crafts[deed.craft].name}. ${person.name} ${deed.does}`}
      onClick={() => {
        seek(deed.start);
      }}
      {...stylex.props(
        styles.block,
        styles.at(shareIn(of, deed.start)),
        styles.wide(wideIn(of, room)),
        styles.down(lane * LANE + 4),
        styles.deed(person.hue),
        deed.end === undefined && styles.moment,
        says && styles.speech(person.hue),
        now && styles.lit(person.hue),
      )}
    >
      <Icon name={crafts[deed.craft].icon} size={12} />
      <span {...stylex.props(styles.does)}>{says ? `“${deed.line}”` : deed.does}</span>
    </button>
  );
};
