import { Avatar, Icon, Text } from "@underpaint/design";
import { color, corner, leading, motion, size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useMemo } from "react";

import { clock, named, seconds, type Shot, shotAt } from "./desk.ts";
import { lay, type Laid } from "./lanes.ts";
import { KeyPeek } from "./marks.tsx";
import { names } from "./names.stylex.ts";
import { useMoment } from "./player.ts";
import { howOf, type Person, useStudio } from "./studio.ts";

const LANE = 24;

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
  lane: { position: "relative", flex: "1", marginRight: space.s12 },
  ruler: { position: "sticky", top: 0, zIndex: 3, height: "24px", backgroundColor: color.sheet },
  corner: { zIndex: 6 },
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
    width: "24px",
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
  note: { color: color.body },
  bright: { opacity: 1, scale: "1.3" },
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

/** Seconds between two numbers, so that they never touch. */
const stepOf = (total: number, zoom: number): number =>
  [0.5, 1, 2, 5, 10, 30].find((step) => (total / zoom / step) * 1 <= 14) ?? 60;

export const Ruler = ({ total, zoom }: { total: number; zoom: number }): ReactElement => {
  const step = stepOf(total, zoom);
  const ticks = Array.from({ length: Math.floor((total / step) * 5) + 1 }, (_, index) => index);
  return (
    <div {...stylex.props(styles.track, styles.ruler)}>
      <span {...stylex.props(styles.name, styles.corner)} />
      <div {...stylex.props(styles.lane)}>
        {ticks.map((tick) => {
          const time = (tick * step) / 5;
          const whole = tick % 5 === 0;
          return (
            <span key={tick}>
              <i {...stylex.props(styles.tick, whole && styles.second, styles.at(time / total))} />
              {whole && time < total - step * 0.4 ? (
                <span {...stylex.props(styles.number, styles.at(time / total))}>{Number(time.toFixed(1))}</span>
              ) : undefined}
            </span>
          );
        })}
      </div>
    </div>
  );
};

export const Shots = (): ReactElement => {
  const { desk } = useStudio();
  return (
    <Track height={52} name={<span {...stylex.props(styles.name)}>Shots</span>}>
      {desk.shots.map((shot) => (
        <Clip key={shot.id} shot={shot} />
      ))}
    </Track>
  );
};

const Clip = ({ shot }: { shot: Shot }): ReactElement => {
  const { desk, player, open } = useStudio();
  const now = useMoment(player, (time) => shotAt(desk, time).id === shot.id);
  const total = seconds(desk);
  const stills = desk.stills.filter((_, at) => desk.keys[at]?.shot === shot.id);
  return (
    <button
      type="button"
      onClick={(event) => {
        open({ kind: "shot", id: shot.id }, howOf(event));
      }}
      {...stylex.props(
        styles.clip,
        styles.at(shot.start / total),
        styles.wide((shot.end - shot.start) / total),
        now && styles.playing,
      )}
    >
      {stills.map((still) => (
        <img key={still} src={still} alt="" draggable={false} {...stylex.props(styles.frame)} />
      ))}
      <span {...stylex.props(styles.title)}>{named(shot.id)}</span>
    </button>
  );
};

export const Keys = (): ReactElement => {
  const { desk, place, open } = useStudio();
  const total = seconds(desk);
  return (
    <Track height={30} name={<span {...stylex.props(styles.name)}>Keys</span>}>
      {desk.keys.map((key, at) => (
        <KeyPeek key={key.film} at={at}>
          <button
            type="button"
            aria-label={`Key frame at ${clock(key.film)}: ${key.why}`}
            onClick={(event) => {
              open({ kind: "key", at }, howOf(event));
            }}
            {...stylex.props(
              styles.key,
              styles.at(key.film / total),
              place.kind === "key" && place.at === at && styles.bright,
            )}
          >
            <Icon name="diamond" />
          </button>
        </KeyPeek>
      ))}
    </Track>
  );
};

/** Where somebody wrote something, once anybody has. */
export const NoteTrack = (): ReactElement | undefined => {
  const { desk, notes } = useStudio();
  if (notes.list.length === 0) return undefined;
  const total = seconds(desk);
  return (
    <Track height={30} name={<span {...stylex.props(styles.name)}>Notes</span>}>
      {notes.list.map((note) => (
        <button
          key={note.id}
          type="button"
          aria-label={`Note on ${note.spot.view} at ${clock(note.spot.time)}`}
          onClick={() => {
            void notes.open(note);
          }}
          {...stylex.props(styles.key, styles.note, styles.at(note.spot.time / total))}
        >
          <Icon name="note" />
        </button>
      ))}
    </Track>
  );
};

export const PersonTrack = ({ person }: { person: Person }): ReactElement => {
  const { desk, chosen: picked, open } = useStudio();
  const total = seconds(desk);
  const laid = useMemo(() => {
    const deeds = desk.shots.flatMap((shot) => shot.deeds.filter(({ who }) => who === person.name));
    return lay(deeds, total);
  }, [desk, person.name, total]);
  const lanes = Math.max(1, ...laid.map(({ lane }) => lane + 1));
  const chosen = picked === person.id;
  return (
    <Track
      height={lanes * LANE + 6}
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
        </button>
      }
    >
      {laid.map((one) => (
        <Block key={`${one.deed.start} ${one.deed.does}`} {...one} person={person} total={total} />
      ))}
    </Track>
  );
};

const Block = ({ deed, lane, room, person, total }: Laid & { person: Person; total: number }): ReactElement => {
  const { player, seek } = useStudio();
  const now = useMoment(player, (time) => time >= deed.start - 0.02 && time < (deed.end ?? deed.start + 0.4));
  return (
    <button
      type="button"
      title={`${person.name} ${deed.does}`}
      onClick={() => {
        seek(deed.start);
      }}
      {...stylex.props(
        styles.block,
        styles.at(deed.start / total),
        styles.wide(room / total),
        styles.down(lane * LANE + 5),
        styles.deed(person.hue),
        deed.end === undefined && styles.moment,
        now && styles.lit(person.hue),
      )}
    >
      {deed.does}
    </button>
  );
};
