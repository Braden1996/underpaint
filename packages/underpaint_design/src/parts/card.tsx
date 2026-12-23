import { Collapsible } from "@base-ui/react/collapsible";
import * as stylex from "@stylexjs/stylex";
import { type MouseEvent, type ReactElement, type ReactNode, useState } from "react";

import { color, corner, leading, media, motion, size, space } from "../tokens.stylex.ts";
import { Adornment } from "./adornment.tsx";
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

/** A card at the side of a page. Its name folds it. */
export const Root = ({ title, end, children }: Props): ReactElement => {
  const [open, fold] = useState(true);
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
  <div {...stylex.props(styles.rows)}>{children}</div>
);
