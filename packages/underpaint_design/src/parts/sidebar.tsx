import { Collapsible } from "@base-ui/react/collapsible";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useState } from "react";

import { color, control, corner, media, motion, size, space } from "../tokens.stylex.ts";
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
  lists: { paddingInline: space.s12, paddingBottom: space.s16 },
  foot: {
    display: "flex",
    alignItems: "center",
    gap: space.s6,
    flex: "none",
    minHeight: "36px",
    paddingInline: space.s12,
  },
  links: { display: "flex", flexDirection: "column", gap: "1px", paddingTop: space.s4 },
  group: { paddingTop: space.s16 },
  title: { display: "flex", alignItems: "center", marginBottom: space.s2 },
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
    overflow: "hidden",
    height: { default: "var(--collapsible-panel-height)", ":is([data-starting-style], [data-ending-style])": 0 },
    transitionProperty: "height",
    transitionDuration: { default: motion.leave, [media.still]: "0ms" },
    transitionTimingFunction: motion.out,
  },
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

/** The lists. What scrolls out at the top fades into the ground. */
export const Lists = ({ children }: { children: ReactNode }): ReactElement => (
  <Scroll over="frame">
    <div {...stylex.props(styles.lists)}>{children}</div>
  </Scroll>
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
  count?: number;
  /** Whether its rows are in sight at first. */
  open?: boolean;
  children: ReactNode;
}

/** Rows under a name that folds them away. */
export const Group = ({ title, count, open: first = true, children }: GroupProps): ReactElement => {
  const [open, fold] = useState(first);
  return (
    <Collapsible.Root open={open} onOpenChange={fold} {...stylex.props(styles.group)}>
      <h2 {...stylex.props(styles.title)}>
        <Collapsible.Trigger {...stylex.props(styles.name)}>
          {title}
          {count === undefined ? undefined : <span {...stylex.props(styles.count)}>{count}</span>}
          <span {...stylex.props(styles.arrow)}>
            <Arrow open={open} />
          </span>
        </Collapsible.Trigger>
      </h2>
      <Collapsible.Panel {...stylex.props(styles.panel)}>{children}</Collapsible.Panel>
    </Collapsible.Root>
  );
};
