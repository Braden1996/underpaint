import * as stylex from "@stylexjs/stylex";
import type { MouseEvent, ReactElement, ReactNode } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { Adornment } from "./adornment.tsx";
import { color, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  grid: (least: number) => ({
    display: "grid",
    gridTemplateColumns: `repeat(auto-fill, minmax(min(${least}px, 100%), 1fr))`,
    gap: space.s8,
  }),
  fill: (least: number) => ({
    display: "grid",
    gridTemplateColumns: `repeat(auto-fit, minmax(min(${least}px, 100%), 1fr))`,
    gap: space.s6,
  }),
  /** Nothing but the picture, with its words on it. */
  label: {
    position: "absolute",
    insetInline: 0,
    bottom: 0,
    display: "flex",
    alignItems: "center",
    gap: space.s6,
    paddingInline: space.s8,
    paddingBottom: space.s6,
    paddingTop: "22px",
    color: "#fff",
    fontSize: size.note,
    lineHeight: leading.note,
    fontWeight: 500,
    backgroundImage: "linear-gradient(to top, rgb(0 0 0 / 0.72), rgb(0 0 0 / 0.4) 55%, transparent)",
  },
  press: {
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    outline: "none",
    "::after": {
      content: "''",
      position: "absolute",
      insetInline: 0,
      bottom: 0,
      top: "-1000px",
      borderRadius: corner.row,
    },
  },
  still: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
  trail: { marginLeft: "auto", flex: "none", opacity: 0.8, fontVariantNumeric: "tabular-nums" },
  frameBox: { position: "relative", display: "flex", overflow: "hidden" },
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
    display: "grid",
    placeItems: "center",
    flex: "none",
    width: "100%",
    aspectRatio: String(shape),
    overflow: "hidden",
    color: color.faint,
    backgroundColor: color.well,
  }),
  image: { display: "block", width: "100%", height: "100%", minHeight: 0, objectFit: "cover" },
  bare: { backgroundColor: color.ground },
  part: (at: number) => ({ objectPosition: `${at * 100}% 50%` }),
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
  lead: { display: "grid", color: color.quiet },
  name: { display: "-webkit-box", overflow: "hidden", WebkitBoxOrient: "vertical", WebkitLineClamp: 2 },
  foot: { display: "flex", alignItems: "center", gap: space.s6, marginTop: "auto", flexWrap: "wrap" },
});

/** Tiles in as many columns as fit. They fill the line, also when they are few. */
export const Fill = ({ least, children }: { least: number; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.fill(least))}>{children}</div>
);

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

interface PictureProps {
  src: string | undefined;
  shape: number;
  /** Which part of a picture that is wider than the tile, from 0 at its left end to 1. The middle without it. */
  at?: number;
  /** A drawing with nothing behind it, which stands on the grey of a studio. */
  bare?: boolean;
  /** Stands there while there is no picture. */
  icon?: IconName;
}

/** The frame has its shape before the picture comes, or a wall of them would fall flat until then. */
export const Picture = ({ src, shape, at = 0.5, bare = false, icon }: PictureProps): ReactElement => (
  <div {...stylex.props(styles.frame(shape), bare && styles.bare)}>
    {src !== undefined && (
      <img src={src} alt="" loading="lazy" draggable={false} {...stylex.props(styles.image, styles.part(at))} />
    )}
    {src === undefined && icon !== undefined && <Icon name={icon} size={20} />}
  </div>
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
    {icon === undefined ? undefined : (
      <span {...stylex.props(styles.lead)}>
        <Adornment room={18}>{icon}</Adornment>
      </span>
    )}
    <span title={children} {...stylex.props(styles.name)}>
      {children}
    </span>
  </button>
);

interface LabelProps {
  /** Before the name: what kind of thing it is. */
  icon?: ReactNode;
  /** At the right end. */
  end?: ReactNode;
  onClick: (event: MouseEvent) => void;
  children: string;
}

/** A picture with its name on it. The whole picture can be pressed. */
export const Labelled = (props: LabelProps & { picture: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.frameBox)}>
    {props.picture}
    <div {...stylex.props(styles.label)}>
      {props.icon === undefined ? undefined : <Adornment room={16}>{props.icon}</Adornment>}
      <button
        type="button"
        title={props.children}
        onClick={props.onClick}
        onAuxClick={(event) => {
          if (event.button === 1) props.onClick(event);
        }}
        {...stylex.props(styles.press)}
      >
        {props.children}
      </button>
      <span {...stylex.props(styles.trail)}>{props.end}</span>
    </div>
  </div>
);

/** A picture with its name on it that nobody can press. */
export const Frame = (props: Omit<LabelProps, "onClick"> & { picture: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.frameBox)}>
    {props.picture}
    <div {...stylex.props(styles.label)}>
      {props.icon === undefined ? undefined : <Adornment room={16}>{props.icon}</Adornment>}
      <span title={props.children} {...stylex.props(styles.still)}>
        {props.children}
      </span>
      <span {...stylex.props(styles.trail)}>{props.end}</span>
    </div>
  </div>
);

/** Its attributes, as chips. */
export const Foot = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.foot)}>{children}</div>
);
