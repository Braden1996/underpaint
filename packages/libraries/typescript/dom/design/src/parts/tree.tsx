import { Collapsible } from "@base-ui/react/collapsible";
import * as stylex from "@stylexjs/stylex";
import { createContext, type ReactElement, type ReactNode, use, useMemo, useState } from "react";

import { color, corner, media, motion } from "../tokens.stylex.ts";

/** Pixels from the left edge of a row to the middle of its icon. */
const STEM = 16;
/** Pixels from there to the row of a child. */
const REACH = 9;
/** How far a twig falls before it lands. */
const FALL = 5;

const styles = stylex.create({
  item: { position: "relative" },
  line: { position: "relative", display: "flex", alignItems: "center" },
  inside: (stem: number) => ({ paddingLeft: `${stem + REACH}px` }),
  gap: { display: "flex", flexDirection: "column", gap: "1px" },
  /** The same gap under their parent, so that every row of a tree is one step below the row above. */
  under: { paddingTop: "1px" },
  /** From the row above down to where the twig of this child leaves. The first one keeps clear of the icon above. */
  into: (stem: number, middle: number) => ({
    position: "absolute",
    left: `${stem - 0.5}px`,
    top: { default: "-1px", ":is(li:first-child > div > *)": "2px" },
    bottom: `${middle + FALL}px`,
    width: "1px",
    backgroundColor: color.twig,
    pointerEvents: "none",
  }),
  /** On from there to the next child, past everything that hangs under this one. */
  on: (stem: number, middle: number) => ({
    display: { default: "block", ":is(li:last-child > *)": "none" },
    position: "absolute",
    left: `${stem - 0.5}px`,
    top: `${middle - FALL}px`,
    bottom: 0,
    width: "1px",
    backgroundColor: color.twig,
    pointerEvents: "none",
  }),
  twig: (stem: number, middle: number) => ({
    position: "absolute",
    left: `${stem - 0.5}px`,
    top: `${middle - FALL}px`,
    color: color.twig,
    pointerEvents: "none",
  }),
  toggle: {
    position: "relative",
    zIndex: 1,
    display: "grid",
    placeItems: "center",
    flex: "none",
    width: "18px",
    height: { default: "18px", [media.finger]: "44px" },
    marginLeft: "-4px",
    borderRadius: corner.small,
    color: { default: color.faint, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    outlineColor: color.accent,
  },
  arrow: { transitionProperty: "rotate", transitionDuration: { default: motion.leave, [media.still]: "0ms" } },
  folded: { rotate: "-90deg" },
  panel: {
    overflow: "hidden",
    height: { default: "var(--collapsible-panel-height)", ":is([data-starting-style], [data-ending-style])": 0 },
    transitionProperty: "height",
    transitionDuration: { default: motion.leave, [media.still]: "0ms" },
    transitionTimingFunction: motion.out,
  },
});

/** Where the children of this item hang, or nothing at the root. */
const Hanging = createContext<{ stem: number; middle: number } | undefined>(undefined);
const Indent = createContext(0);
const Folding = createContext<{ open: boolean } | undefined>(undefined);

/** A small arrow that says whether something is open. */
export const Arrow = ({ open }: { open: boolean }): ReactElement => (
  <svg
    width={8}
    height={8}
    viewBox="0 0 8 8"
    aria-hidden="true"
    {...stylex.props(styles.arrow, !open && styles.folded)}
  >
    <path
      d="M1.4 2.2H6.6C7 2.2 7.2 2.6 7 2.9L4.5 6.1C4.2 6.4 3.8 6.4 3.5 6.1L1 2.9C0.8 2.6 1 2.2 1.4 2.2Z"
      fill="currentColor"
    />
  </svg>
);

/** The top of a tree. An indent lines its icons up with whatever is above it. */
export const Root = (props: { label: string; indent?: number; children: ReactNode }): ReactElement => {
  const { label, indent = 0, children } = props;
  return (
    <Indent value={indent}>
      <ul aria-label={label} {...stylex.props(styles.gap)}>
        {children}
      </ul>
    </Indent>
  );
};

interface ItemProps {
  /** The line itself, of any kind, as high as its parent said. */
  row: ReactNode;
  /** Whether what hangs under it is in sight at first. */
  open?: boolean;
  /** Something under it is happening. It unfolds when that begins, and folds again after it, unless somebody unfolded it. */
  holds?: boolean;
  /** `Children`, when it has any. */
  children?: ReactNode;
}

/** One thing in a tree, and what hangs under it. */
export const Item = ({ row, open: first = true, holds = false, children }: ItemProps): ReactElement => {
  const hanging = use(Hanging);
  const indent = use(Indent);
  const [open, fold] = useState(first || holds);
  const [held, keep] = useState(holds);
  // Whether nobody but the film unfolded it.
  const [lent, lend] = useState(holds && !first);
  if (held !== holds) {
    keep(holds);
    if (holds && !open) lend(true);
    if (holds) fold(true);
    else if (lent) {
      lend(false);
      fold(false);
    }
  }
  const folding = useMemo(() => ({ open }), [open]);
  const line = hanging ? (
    <>
      <i {...stylex.props(styles.on(hanging.stem, hanging.middle))} />
      <div {...stylex.props(styles.line, styles.inside(hanging.stem))}>
        <i {...stylex.props(styles.into(hanging.stem, hanging.middle))} />
        <svg
          width={REACH}
          height={FALL + 1}
          viewBox={`0 0 ${REACH} ${FALL + 1}`}
          fill="none"
          aria-hidden="true"
          {...stylex.props(styles.twig(hanging.stem, hanging.middle))}
        >
          <path d={`M0.5 0C0.5 1.6 1 2.2 2.4 2.9L${REACH - 1.5} ${FALL + 0.3}`} stroke="currentColor" />
        </svg>
        {row}
      </div>
    </>
  ) : (
    <div {...stylex.props(styles.line, styles.inside(indent - REACH))}>{row}</div>
  );
  if (children === undefined) return <li {...stylex.props(styles.item)}>{line}</li>;
  return (
    <Folding value={folding}>
      <Collapsible.Root
        open={open}
        onOpenChange={(next) => {
          lend(false);
          fold(next);
        }}
        render={<li {...stylex.props(styles.item)} />}
      >
        {line}
        {children}
      </Collapsible.Root>
    </Folding>
  );
};

/** Folds and unfolds the item that it stands in. */
export const Toggle = ({ of }: { of: string }): ReactElement => {
  const open = use(Folding)?.open ?? true;
  return (
    <Collapsible.Trigger aria-label={`${open ? "Fold" : "Unfold"} ${of}`} {...stylex.props(styles.toggle)}>
      <Arrow open={open} />
    </Collapsible.Trigger>
  );
};

interface ChildrenProps {
  /** How high the rows of the children are. A twig lands in the middle. */
  row?: 28 | 32 | 44;
  children: ReactNode;
}

/** What hangs under an item. Thin lines run down from the middle of its icon and land in the middle of each child. */
export const Children = ({ row = 28, children }: ChildrenProps): ReactElement => {
  const above = use(Hanging);
  const indent = use(Indent);
  const hanging = useMemo(
    () => ({ stem: (above ? above.stem + REACH : indent) + STEM, middle: row / 2 }),
    [above, indent, row],
  );
  return (
    <Collapsible.Panel {...stylex.props(styles.panel)}>
      <Hanging value={hanging}>
        <ul {...stylex.props(styles.gap, styles.under)}>{children}</ul>
      </Hanging>
    </Collapsible.Panel>
  );
};
