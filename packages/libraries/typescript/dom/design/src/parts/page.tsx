import * as stylex from "@stylexjs/stylex";
import { createContext, type ReactElement, type ReactNode, use } from "react";

import { Icon } from "../icons/icon.tsx";
import type { IconName } from "../icons/shapes.ts";
import { type Ends, Scroll } from "./scroll.tsx";
import { color, control, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  bar: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: space.s8,
    flex: "none",
    height: control.bar,
    paddingLeft: space.s16,
    paddingRight: space.s8,
    borderBottomWidth: "1px",
    borderBottomStyle: "solid",
    borderBottomColor: color.line,
  },
  tools: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: space.s8,
    flex: "none",
    height: control.bar,
    paddingInline: space.s8,
  },
  side: { display: "flex", alignItems: "center", gap: space.s6 },
  body: { display: "flex", flex: "1", minHeight: 0 },
  column: {
    maxWidth: "776px",
    marginInline: "auto",
    paddingInline: { default: "40px", [media.phone]: space.s16 },
    paddingTop: { default: space.s32, [media.phone]: space.s16 },
    paddingBottom: "64px",
  },
  wide: { maxWidth: "none", paddingInline: space.s8, paddingTop: space.s8 },
  rail: { display: "flex", flexDirection: "column", flex: "none", width: "304px" },
  /** One pixel at the sides and the top for the edges of the cards. */
  cards: {
    display: "flex",
    flexDirection: "column",
    gap: space.s8,
    paddingTop: space.s8,
    paddingLeft: "1px",
    paddingRight: space.s8,
    paddingBottom: space.s8,
  },
  flush: { paddingTop: "1px" },
  crumbs: { display: "flex", alignItems: "center", gap: space.s2 },
  crumb: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s6,
    height: control.small,
    paddingInline: space.s6,
    marginLeft: { default: 0, ":first-child": "-6px" },
    borderRadius: "6px",
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 500,
    color: color.ink,
    outlineColor: color.accent,
  },
  press: {
    flexShrink: 0,
    backgroundColor: { default: "transparent", ":hover": color.hover },
    transitionProperty: "background-color",
    transitionDuration: { default: motion.leave, ":hover": "0ms" },
  },
  words: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
  between: { display: "grid", color: color.quiet },
  badge: {
    display: "grid",
    placeItems: "center",
    width: "28px",
    height: "28px",
    marginBottom: space.s12,
    borderRadius: corner.row,
    color: color.body,
    backgroundColor: color.chosen,
  },
  head: { paddingBottom: space.s16 },
  part: { paddingTop: space.s24 },
  partHead: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    minHeight: "28px",
    paddingBottom: space.s6,
    fontSize: size.text,
    lineHeight: leading.text,
    fontWeight: 500,
    color: color.quiet,
  },
});

/** Under every page is the line of the clock. */
const UNDER: Ends = ["bottom"];
const ROUND: Ends = ["top", "bottom"];
const Lines = createContext<Ends>(UNDER);

/** Where this page is, at the top of it. */
export const Bar = ({ end, children }: { end?: ReactNode; children: ReactNode }): ReactElement => (
  <header {...stylex.props(styles.bar)}>
    <nav aria-label="Where this is" {...stylex.props(styles.crumbs)}>
      {children}
    </nav>
    <div {...stylex.props(styles.side)}>{end}</div>
  </header>
);

interface CrumbProps {
  icon?: ReactNode;
  /** Goes there. The last one is where you are, and has none. */
  onClick?: () => void;
  children: ReactNode;
}

export const Crumb = ({ icon, onClick, children }: CrumbProps): ReactElement => {
  const inside = (
    <>
      {icon}
      <span {...stylex.props(styles.words)}>{children}</span>
    </>
  );
  if (!onClick) {
    return (
      <h1 aria-current="page" {...stylex.props(styles.crumb)}>
        {inside}
      </h1>
    );
  }
  return (
    <>
      <button type="button" onClick={onClick} {...stylex.props(styles.crumb, styles.press)}>
        {inside}
      </button>
      <span aria-hidden="true" {...stylex.props(styles.between)}>
        <Icon name="forward" size={14} />
      </span>
    </>
  );
};

/** What can be done with this page, in one line under its name. */
export const Tools = ({ end, children }: { end?: ReactNode; children?: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.tools)}>
    <div {...stylex.props(styles.side)}>{children}</div>
    <div {...stylex.props(styles.side)}>{end}</div>
  </div>
);

interface BodyProps {
  rail?: ReactNode;
  /** Under the line of tools, which leave room enough. Without them the page begins at the line under its name. */
  tooled?: boolean;
  children: ReactNode;
}

/** The page itself, with a rail beside it. */
export const Body = ({ rail, tooled = false, children }: BodyProps): ReactElement => (
  <Lines value={tooled ? UNDER : ROUND}>
    <div {...stylex.props(styles.body)}>
      {children}
      {rail !== undefined && rail !== null && rail !== false ? (
        <aside {...stylex.props(styles.rail)}>
          <Scroll lines={tooled ? UNDER : ROUND}>
            <div {...stylex.props(styles.cards, tooled && styles.flush)}>{rail}</div>
          </Scroll>
        </aside>
      ) : undefined}
    </div>
  </Lines>
);

interface ColumnProps {
  wide?: boolean;
  /** Right under the tools, which leave room enough. */
  flush?: boolean;
  /** It holds groups whose names stay at the top. The rows go under them as under a line. */
  heads?: boolean;
  children: ReactNode;
}

/** What scrolls: a column to read, or a list as wide as the page. */
export const Column = ({ wide = false, flush = false, heads = false, children }: ColumnProps): ReactElement => (
  <Scroll bar lines={heads ? ROUND : use(Lines)}>
    <div {...stylex.props(styles.column, wide && styles.wide, flush && styles.flush)}>{children}</div>
  </Scroll>
);

/** The kind of thing that this page is about, above its name. */
export const Badge = ({ icon }: { icon: IconName }): ReactElement => (
  <span {...stylex.props(styles.badge)}>
    <Icon name={icon} />
  </span>
);

export const Head = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.head)}>{children}</div>
);

/** A part of a page to read, with its name above it. */
export const Part = (props: { title: string; end?: ReactNode; children: ReactNode }): ReactElement => (
  <section aria-label={props.title} {...stylex.props(styles.part)}>
    <h2 {...stylex.props(styles.partHead)}>
      {props.title}
      {props.end}
    </h2>
    {props.children}
  </section>
);
