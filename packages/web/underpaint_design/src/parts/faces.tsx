import * as stylex from "@stylexjs/stylex";
import type { MouseEvent, ReactElement, ReactNode } from "react";

import { color, corner, leading, motion, size, space } from "../tokens.stylex.ts";
import { type Adorned, Adornment } from "./adornment.tsx";
import { useShelf } from "./shelf.tsx";

const styles = stylex.create({
  grid: {
    display: "grid",
    gridTemplateColumns: "repeat(auto-fill, minmax(66px, 1fr))",
    gap: space.s2,
    paddingInline: space.s4,
    paddingBottom: space.s4,
  },
  /** Two rows, and on to the right. */
  flow: {
    gridTemplateColumns: "none",
    gridTemplateRows: "repeat(2, 88px)",
    gridAutoFlow: "column",
    gridAutoColumns: "minmax(0, 84px)",
  },
  one: {
    display: "flex",
    flexDirection: "column",
    alignItems: "center",
    gap: space.s6,
    width: "100%",
    minWidth: 0,
    paddingTop: space.s8,
    paddingBottom: space.s6,
    paddingInline: space.s2,
    borderRadius: corner.row,
    fontSize: size.note,
    lineHeight: leading.note,
    fontWeight: 500,
    color: { default: color.body, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    outlineColor: color.accent,
    outlineOffset: "-2px",
    transitionProperty: "background-color, color",
    transitionDuration: { default: motion.leave, ":hover": "0ms" },
  },
  name: {
    maxWidth: "100%",
    overflow: "hidden",
    textOverflow: "ellipsis",
    whiteSpace: "nowrap",
  },
  end: {
    display: "flex",
    alignItems: "center",
    gap: space.s4,
    marginTop: "-4px",
    fontWeight: 400,
    color: color.quiet,
    fontVariantNumeric: "tabular-nums",
  },
});

/** Faces that stand in one column of a shelf. */
export const EACH = 8;

/** Avatars beside each other, each with its name under it. */
export const Grid = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.grid, useShelf() && styles.flow)}>{children}</div>
);

interface Props {
  icon: Adorned;
  end?: ReactNode;
  onClick: (event: MouseEvent) => void;
  children: string;
}

/** One of them. The whole of it can be pressed. */
export const One = ({ icon, end, onClick, children }: Props): ReactElement => (
  <button
    type="button"
    title={children}
    onClick={onClick}
    onAuxClick={(event) => {
      if (event.button === 1) onClick(event);
    }}
    {...stylex.props(styles.one)}
  >
    <Adornment room={40} of={icon} />
    <span {...stylex.props(styles.name)}>{children}</span>
    {end === undefined ? undefined : <span {...stylex.props(styles.end)}>{end}</span>}
  </button>
);
