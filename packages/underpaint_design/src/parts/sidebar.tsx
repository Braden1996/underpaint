import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useId, useState } from "react";

import { color, control, corner, media, motion, size, space } from "../tokens.stylex.ts";
import { type Adorned, Adornment } from "./adornment.tsx";
import { Scroll } from "./scroll.tsx";
import { Arrow } from "./tree.tsx";

const styles = stylex.create({
  root: { display: "flex", flexDirection: "column", height: "100%" },
  head: {
    display: "flex",
    alignItems: "center",
    gap: space.s2,
    flex: "none",
    height: control.bar,
    paddingInline: space.s12,
  },
  lists: {
    display: "flex",
    flexDirection: "column",
    flex: "1",
    minHeight: 0,
    paddingInline: space.s12,
    paddingBottom: space.s8,
    /** Only a very low window needs it. */
    overflowY: "auto",
    scrollbarWidth: "none",
  },
  foot: {
    display: "flex",
    alignItems: "center",
    gap: space.s6,
    flex: "none",
    minHeight: "36px",
    paddingInline: space.s12,
  },
  links: { display: "flex", flexDirection: "column", flex: "none", gap: "1px" },
  /** Its name and its rows stand in the column of the lists themselves, or they could not share the height. */
  group: { display: "contents" },
  title: { display: "flex", alignItems: "center", flex: "none", marginTop: space.s12, marginBottom: space.s2 },
  name: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s6,
    flex: "1",
    height: { default: control.row, [media.finger]: control.finger },
    paddingInline: space.s8,
    borderRadius: corner.row,
    fontSize: size.small,
    fontWeight: 500,
    color: { default: color.quiet, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    outlineColor: color.accent,
    outlineOffset: "-2px",
  },
  arrow: { color: color.faint },
  count: { fontWeight: 450, color: color.faint, fontVariantNumeric: "tabular-nums" },
  panel: {
    display: "flex",
    flexDirection: "column",
    flex: "1 1 0",
    overflow: "hidden",
    transitionProperty: "max-height, min-height",
    transitionDuration: { default: motion.calm, [media.still]: "0ms" },
    transitionTimingFunction: motion.out,
  },
  /** Never less than three rows, and never more than there are. */
  high: (height: number) => ({ maxHeight: `${height}px`, minHeight: `${Math.min(height, 86)}px` }),
  shut: { maxHeight: 0, minHeight: 0 },
});

/** What is at the left of every page: a head, lists that scroll, and a foot. */
export const Root = ({ label, children }: { label: string; children: ReactNode }): ReactElement => (
  <nav aria-label={label} {...stylex.props(styles.root)}>
    {children}
  </nav>
);

export const Head = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.head)}>{children}</div>
);

/** The lists, which share the height that there is. */
export const Lists = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.lists)}>{children}</div>
);

export const Foot = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.foot)}>{children}</div>
);

/** Rows without a name above them. */
export const Links = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.links)}>{children}</div>
);

interface GroupProps {
  title: string;
  /** What is in it. */
  icon?: Adorned;
  count?: number;
  /** Whether its rows are in sight at first. */
  open?: boolean;
  children: ReactNode;
}

/**
 * Rows under a name that folds them away. The open groups share the height of the sidebar: each takes what its rows need,
 * and where that is too much they get equal parts and scroll inside. So the names of all groups are always in sight.
 */
export const Group = ({ title, icon, count, open: first = true, children }: GroupProps): ReactElement => {
  const [open, fold] = useState(first);
  const [high, grow] = useState(0);
  const id = useId();
  return (
    <section aria-label={title} {...stylex.props(styles.group)}>
      <h2 {...stylex.props(styles.title)}>
        <button
          type="button"
          aria-expanded={open}
          aria-controls={id}
          onClick={() => {
            fold(!open);
          }}
          {...stylex.props(styles.name)}
        >
          {icon === undefined ? undefined : <Adornment room={16} of={icon} />}
          {title}
          {count === undefined ? undefined : <span {...stylex.props(styles.count)}>{count}</span>}
          <span {...stylex.props(styles.arrow)}>
            <Arrow open={open} />
          </span>
        </button>
      </h2>
      <div id={id} inert={!open} {...stylex.props(styles.panel, open ? styles.high(high) : styles.shut)}>
        <Scroll over="frame" onHeight={grow}>
          {children}
        </Scroll>
      </div>
    </section>
  );
};
