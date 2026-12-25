import { color, corner, leading, media, motion, size, space } from "@underpaint/design/tokens.stylex.ts";
import { IconButton } from "@underpaint/design";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { names } from "./names.stylex.ts";
import type { Stretch } from "./player.ts";

export const LANE = 24;

/** What every track needs: the stretch of the movie that it shows. */
export interface TrackProps {
  of: Stretch;
}

export const shareIn = ([from, to]: Stretch, time: number): number => (time - from) / (to - from);
export const wideIn = ([from, to]: Stretch, seconds: number): number => seconds / (to - from);
export const isIn = ([from, to]: Stretch, start: number, end = start): boolean => start < to && end >= from;

export const styles = stylex.create({
  track: {
    position: "relative",
    display: "flex",
    borderBottomWidth: "1px",
    borderBottomStyle: "solid",
    borderBottomColor: color.line,
  },
  /** The names stay while the film scrolls under them. */
  side: {
    position: "sticky",
    left: 0,
    zIndex: 5,
    display: "flex",
    flex: "none",
    width: names.width,
    backgroundColor: color.sheet,
    borderRightWidth: "1px",
    borderRightStyle: "solid",
    borderRightColor: color.line,
  },
  label: { display: "flex", flex: "1", minWidth: 0 },
  name: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    flex: "1",
    minWidth: 0,
    paddingInline: space.s12,
    fontSize: size.text,
    lineHeight: leading.text,
    color: { default: color.body, ":is(button):hover": color.ink },
    outlineOffset: "-2px",
    outlineColor: color.accent,
  },
  eye: {
    position: "absolute",
    right: space.s6,
    top: "50%",
    translate: "0 -50%",
    borderRadius: "6px",
    backgroundColor: color.sheet,
    opacity: { default: 0, ":is(div:hover > *, :focus-within)": 1, [media.finger]: 1 },
  },
  shut: { opacity: 1 },
  /** Off the stage: still there, in grey, and out of the way. */
  off: { opacity: 0.32, filter: "grayscale(1)" },
  chosen: { color: color.ink },
  /** Whoever stands in a group stands a little further in. */
  within: { paddingLeft: "22px" },
  group: { gap: space.s6, fontWeight: 500 },
  arrow: { display: "grid", placeItems: "center", flex: "none", width: "10px", color: color.faint },
  count: { color: color.faint, fontSize: size.note, fontVariantNumeric: "tabular-nums" },
  faces: { marginLeft: "auto", display: "flex", flex: "none" },
  /** Everybody who is there in one stretch shares its height. */
  flag: {
    position: "absolute",
    top: "5px",
    bottom: "5px",
    display: "flex",
    flexDirection: "column",
    gap: "1px",
    borderRadius: "3px",
    overflow: "hidden",
  },
  stripe: { flex: "1 1 0", minHeight: 0 },
  hue: (hue: number) => ({ backgroundColor: `oklch(${color.personFill} ${hue})` }),
  loud: (hue: number) => ({ backgroundColor: `oklch(${color.personInk} ${hue})` }),
  plain: { backgroundColor: color.edge },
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
  mid: { bottom: "8px", height: "10px", borderRadius: "3px" },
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
  /** The place itself is quiet, and what the film stops for is loud. */
  bed: { backgroundColor: color.fill, color: { default: color.faint, ":hover": color.quiet } },
  main: { backgroundColor: color.fillOver, color: { default: color.quiet, ":hover": color.ink } },
  peak: { backgroundColor: color.chosen, color: color.ink, boxShadow: `inset 0 0 0 1px ${color.edge}` },
  bar: {
    position: "absolute",
    bottom: "5px",
    borderRadius: "2px",
    backgroundColor: { default: color.faint, ":hover": color.quiet },
    opacity: 0.6,
    outlineColor: color.accent,
  },
  barNow: { backgroundColor: color.ink, opacity: 1 },
  heard: { color: color.ink, boxShadow: `inset 0 0 0 1px ${color.quiet}` },
  moment: { backgroundColor: "transparent", boxShadow: "inset 2px 0 0 currentColor" },
});

/** The switch at the end of the name of a track. */
export interface Eye {
  /** What it takes off the stage, or silences. */
  of: string;
  icon: "eye" | "sound";
  off: boolean;
  onChange: () => void;
}

interface Props {
  name: ReactNode;
  height: number;
  eye?: Eye;
  children: ReactNode;
}

/** One line of the timeline, with its name at the left. Its eye comes with the pointer, and stays while it is shut. */
export const Track = ({ name, height, eye, children }: Props): ReactElement => (
  <div {...stylex.props(styles.track)}>
    <div {...stylex.props(styles.side)}>
      <div {...stylex.props(styles.label, eye?.off === true && styles.off)}>{name}</div>
      {eye ? (
        <span {...stylex.props(styles.eye, eye.off && styles.shut)}>
          <IconButton
            icon={eye.icon === "eye" ? (eye.off ? "hidden" : "eye") : eye.off ? "mute" : "sound"}
            label={wordsOf(eye)}
            small
            pressed={eye.off}
            onClick={eye.onChange}
          />
        </span>
      ) : undefined}
    </div>
    <div {...stylex.props(styles.lane, styles.high(height), eye?.off === true && styles.off)}>{children}</div>
  </div>
);

const wordsOf = ({ of, icon, off }: Eye): string => {
  if (icon === "sound") return off ? "Turn the sound on" : "Turn the sound off";
  return off ? `Put ${of} back on the stage` : `Take ${of} off the stage`;
};
