import * as stylex from "@stylexjs/stylex";
import type { ComponentProps, MouseEvent, ReactElement, ReactNode } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { color, control, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  row: {
    position: "relative",
    display: "flex",
    alignItems: "center",
    flex: "1",
    borderRadius: corner.row,
    transitionProperty: "background-color, color",
    transitionDuration: { default: motion.leave, ":hover": "0ms" },
  },
  /** In the sidebar and in the cards at the side. */
  nav: {
    gap: space.s8,
    minHeight: { default: control.row, [media.finger]: control.finger },
    paddingInline: space.s8,
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 500,
    color: { default: color.quiet, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover, ":focus-within": color.hover },
  },
  /** On a page, where a row says more. */
  list: {
    gap: space.s8,
    minHeight: control.list,
    paddingLeft: space.s8,
    paddingRight: space.s12,
    fontSize: size.text,
    lineHeight: leading.text,
    color: color.quiet,
    backgroundColor: { default: "transparent", ":hover": color.hover, ":focus-within": color.hover },
  },
  on: { color: color.ink, backgroundColor: { default: color.chosen, ":hover": color.chosen } },
  /** Happening at this second. */
  now: { color: color.ink },
  lead: { display: "grid", placeItems: "center", flex: "none", width: "16px" },
  thumb: {
    flex: "none",
    width: "64px",
    marginBlock: space.s4,
    aspectRatio: "2.2",
    objectFit: "cover",
    borderRadius: corner.small,
    backgroundColor: color.well,
  },
  title: {
    padding: 0,
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    fontWeight: "inherit",
    outline: "none",
    "::after": { content: "''", position: "absolute", inset: 0, borderRadius: corner.row },
  },
  strong: { color: color.ink, fontWeight: 500 },
  ringed: {
    "::after": {
      boxShadow: { default: "none", ":is(button:focus-visible)": `inset 0 0 0 1.5px ${color.accent}` },
    },
  },
  detail: {
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
    flexShrink: 10,
    fontWeight: 400,
    color: color.quiet,
  },
  end: {
    position: "relative",
    zIndex: 1,
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    flex: "none",
    marginLeft: "auto",
    paddingLeft: space.s4,
    fontSize: size.note,
    fontWeight: 450,
    color: color.quiet,
    fontVariantNumeric: "tabular-nums",
    pointerEvents: "none",
  },
  live: { pointerEvents: "auto" },
});

interface RootProps extends Omit<ComponentProps<"div">, "className" | "style"> {
  look?: "nav" | "list";
  /** The row whose page is open. */
  current?: boolean;
  /** Happening at this second. */
  now?: boolean;
  children: ReactNode;
}

/** One line of a list. Everything in it stands on one middle line. */
export const Root = (props: RootProps): ReactElement => {
  const { look = "nav", current = false, now = false, children, ...native } = props;
  return (
    <div {...native} {...stylex.props(styles.row, styles[look], now && styles.now, current && styles.on)}>
      {children}
    </div>
  );
};

/** What kind of thing this is: an icon, a status, a face. */
export const Lead = ({ icon, children }: { icon?: IconName; children?: ReactNode }): ReactElement => (
  <span {...stylex.props(styles.lead)}>{icon === undefined ? children : <Icon name={icon} />}</span>
);

/** A small picture of what the row stands for. */
export const Thumb = ({ src }: { src: string | undefined }): ReactElement => (
  <img src={src} alt="" loading="lazy" draggable={false} {...stylex.props(styles.thumb)} />
);

interface TitleProps extends Omit<ComponentProps<"button">, "className" | "style" | "onClick"> {
  current?: boolean;
  /** In full ink, on a page. In the sidebar the whole row changes its ink. */
  strong?: boolean;
  onClick: (event: MouseEvent) => void;
  children: ReactNode;
}

/** The name. It is a button as large as the row, and what stands at the end of the row lies over it. */
export const Title = ({ current = false, strong = false, onClick, children, ...native }: TitleProps): ReactElement => (
  <button
    type="button"
    {...native}
    aria-current={current ? "page" : undefined}
    onClick={onClick}
    onAuxClick={(event) => {
      if (event.button === 1) onClick(event);
    }}
    {...stylex.props(styles.title, styles.ringed, strong && styles.strong)}
  >
    {children}
  </button>
);

/** More words after the name. They are the first to be cut. */
export const Detail = ({ children }: { children: ReactNode }): ReactElement => (
  <span {...stylex.props(styles.detail)}>{children}</span>
);

/** What stands at the right. It lets the pointer through to the row, unless it is live. */
export const End = ({ live = false, children }: { live?: boolean; children: ReactNode }): ReactElement => (
  <span {...stylex.props(styles.end, live && styles.live)}>{children}</span>
);
