import { Collapsible } from "@base-ui/react/collapsible";
import * as stylex from "@stylexjs/stylex";
import { type MouseEvent, type ReactElement, type ReactNode, useState } from "react";

import { color, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";
import { Adornment } from "./adornment.tsx";
import { Card as ShelfCard, useShelf } from "./shelf.tsx";
import { Arrow } from "./tree.tsx";

const styles = stylex.create({
  card: {
    flex: "none",
    borderRadius: corner.row,
    backgroundColor: color.card,
    boxShadow: color.lift,
    overflow: "hidden",
  },
  head: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    gap: space.s8,
    height: "36px",
    paddingLeft: space.s4,
    paddingRight: space.s12,
    fontSize: size.small,
    lineHeight: leading.small,
    color: color.quiet,
  },
  name: {
    display: "inline-flex",
    alignItems: "center",
    gap: space.s6,
    height: "24px",
    paddingInline: space.s8,
    borderRadius: "6px",
    fontWeight: 500,
    color: { default: color.quiet, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    outlineColor: color.accent,
  },
  full: { height: "100%" },
  ink: { color: color.ink, paddingLeft: space.s6, overflow: "hidden" },
  words: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
  arrow: { color: color.faint },
  body: { paddingInline: space.s12, paddingBottom: space.s12 },
  rows: { display: "flex", flexDirection: "column", gap: "1px", paddingInline: space.s4, paddingBottom: space.s4 },
  /** On a shelf the rows go on in the next column, after as many as `ROWS` says there. */
  flow: {
    display: "grid",
    gridAutoFlow: "column",
    gridTemplateRows: "repeat(6, 28px)",
    gridAutoColumns: "minmax(0, 1fr)",
    columnGap: space.s8,
  },
  panel: {
    overflow: "hidden",
    height: { default: "var(--collapsible-panel-height)", ":is([data-starting-style], [data-ending-style])": 0 },
    transitionProperty: "height",
    transitionDuration: { default: motion.leave, [media.still]: "0ms" },
    transitionTimingFunction: motion.out,
  },
});

interface Props {
  title: string;
  /** At the right of the name. */
  end?: ReactNode;
  children: ReactNode;
}

interface RootProps extends Props {
  /** The columns that it takes on a shelf. */
  span?: number;
}

/** A card at the side of a page, where its name folds it, or on a shelf, where it is as high as all the others. */
export const Root = ({ title, end, span = 1, children }: RootProps): ReactElement => {
  const [open, fold] = useState(true);
  if (useShelf()) {
    return (
      <ShelfCard title={title} end={end} span={span}>
        {children}
      </ShelfCard>
    );
  }
  return (
    <Collapsible.Root open={open} onOpenChange={fold} {...stylex.props(styles.card)}>
      <h2 {...stylex.props(styles.head)}>
        <Collapsible.Trigger {...stylex.props(styles.name)}>
          {title}
          <span {...stylex.props(styles.arrow)}>
            <Arrow open={open} />
          </span>
        </Collapsible.Trigger>
        {end}
      </h2>
      <Collapsible.Panel {...stylex.props(styles.panel)}>{children}</Collapsible.Panel>
    </Collapsible.Root>
  );
};

interface PlainProps extends Props {
  icon: ReactNode;
  onClick: (event: MouseEvent) => void;
}

/** A card on a page. Its name does something, and nothing of it folds. */
export const Plain = ({ title, icon, end, onClick, children }: PlainProps): ReactElement => (
  <div {...stylex.props(styles.card, styles.full)}>
    <h2 {...stylex.props(styles.head)}>
      <button
        type="button"
        onClick={onClick}
        onAuxClick={(event) => {
          if (event.button === 1) onClick(event);
        }}
        {...stylex.props(styles.name, styles.ink)}
      >
        <Adornment room={18}>{icon}</Adornment>
        <span {...stylex.props(styles.words)}>{title}</span>
      </button>
      {end}
    </h2>
    {children}
  </div>
);

/** Words and pictures in a card. */
export const Body = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.body)}>{children}</div>
);

/** Rows in a card. Their icons stand under the name of the card. */
export const Rows = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.rows, useShelf() && styles.flow)}>{children}</div>
);
