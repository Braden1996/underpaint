import * as stylex from "@stylexjs/stylex";
import type { MouseEvent, ReactElement, ReactNode } from "react";

import { color, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  grid: (least: number) => ({
    display: "grid",
    gridTemplateColumns: `repeat(auto-fill, minmax(min(${least}px, 100%), 1fr))`,
    gap: space.s8,
  }),
  tile: {
    position: "relative",
    display: "flex",
    flexDirection: "column",
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: { default: color.card, ":hover": color.float },
    boxShadow: color.lift,
    transitionProperty: "background-color, box-shadow",
    transitionDuration: { default: motion.leave, ":hover": "0ms" },
  },
  now: { boxShadow: `0 0 0 1.5px ${color.key}` },
  current: { boxShadow: `0 0 0 1.5px ${color.accent}` },
  frame: (shape: number) => ({
    width: "100%",
    aspectRatio: String(shape),
    objectFit: "cover",
    backgroundColor: color.well,
  }),
  over: {
    position: "absolute",
    zIndex: 1,
    top: space.s6,
    right: space.s6,
    display: "flex",
    gap: space.s4,
    opacity: { default: 0, ":is(article:hover > *, :focus-within)": 1, [media.finger]: 1 },
    transitionProperty: "opacity",
    transitionDuration: motion.leave,
  },
  words: { display: "flex", flexDirection: "column", gap: space.s8, flex: "1", padding: space.s12 },
  meta: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: space.s8,
    fontSize: size.small,
    lineHeight: leading.small,
    color: color.quiet,
  },
  title: {
    display: "flex",
    gap: space.s8,
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 500,
    color: color.ink,
    outline: "none",
    "::after": {
      content: "''",
      position: "absolute",
      inset: 0,
      borderRadius: corner.row,
      boxShadow: { default: "none", ":is(button:focus-visible)": `inset 0 0 0 1.5px ${color.accent}` },
    },
  },
  lead: { display: "grid", placeItems: "center", flex: "none", height: "18px", color: color.quiet },
  name: { display: "-webkit-box", overflow: "hidden", WebkitBoxOrient: "vertical", WebkitLineClamp: 2 },
  foot: { display: "flex", alignItems: "center", gap: space.s6, marginTop: "auto", flexWrap: "wrap" },
});

/** Tiles in as many columns as fit. */
export const Grid = ({ least = 260, children }: { least?: number; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.grid(least))}>{children}</div>
);

interface RootProps {
  /** Showing at this second. */
  now?: boolean;
  /** Told how far across the pointer is, from 0 to 1, and nothing once it has left. */
  onPoint?: (share: number | undefined) => void;
  children: ReactNode;
}

/** A thing with a picture. */
export const Root = ({ now = false, onPoint, children }: RootProps): ReactElement => (
  <article
    onPointerMove={(event) => {
      const box = event.currentTarget.getBoundingClientRect();
      onPoint?.((event.clientX - box.left) / box.width);
    }}
    onPointerLeave={() => {
      onPoint?.(undefined);
    }}
    {...stylex.props(styles.tile, now && styles.now)}
  >
    {children}
  </article>
);

export const Picture = ({ src, shape }: { src: string | undefined; shape: number }): ReactElement => (
  <img src={src} alt="" loading="lazy" draggable={false} {...stylex.props(styles.frame(shape))} />
);

export const Words = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.words)}>{children}</div>
);

/** Buttons over the picture, at its right. They come with the pointer. */
export const Over = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.over)}>{children}</div>
);

/** Small words above the name, at both sides. */
export const Meta = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.meta)}>{children}</div>
);

interface TitleProps {
  icon?: ReactNode;
  onClick: (event: MouseEvent) => void;
  children: string;
}

/** The name. It is a button as large as the tile. */
export const Title = ({ icon, onClick, children }: TitleProps): ReactElement => (
  <button
    type="button"
    onClick={onClick}
    onAuxClick={(event) => {
      if (event.button === 1) onClick(event);
    }}
    {...stylex.props(styles.title)}
  >
    {icon === undefined ? undefined : <span {...stylex.props(styles.lead)}>{icon}</span>}
    <span title={children} {...stylex.props(styles.name)}>
      {children}
    </span>
  </button>
);

/** Its attributes, as chips. */
export const Foot = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.foot)}>{children}</div>
);
