import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { color, control, corner, leading, media, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  row: {
    position: "relative",
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    width: "100%",
    minHeight: { default: control.row, [media.finger]: control.finger },
    paddingInline: space.s8,
    paddingBlock: space.s4,
    borderRadius: corner.row,
    fontSize: size.text,
    lineHeight: leading.text,
    color: { default: color.body, ":hover": color.ink },
    backgroundColor: { default: "transparent", ":hover": color.hover },
    outlineOffset: "-2px",
    outlineColor: color.ink,
  },
  top: { alignItems: "flex-start" },
  on: { backgroundColor: { default: color.chosen, ":hover": color.chosen }, color: color.ink },
  now: { color: color.ink },
  words: { flex: "1" },
  cut: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
  trail: { flex: "none", color: color.quiet },
});

interface Props {
  lead?: ReactNode;
  trail?: ReactNode;
  children: ReactNode;
  /** Chosen by the person. */
  pressed?: boolean;
  /** Happening at this second. */
  now?: boolean;
  /** As many lines as the words need, instead of one. */
  whole?: boolean;
  onClick: () => void;
}

/** One line of a list that can be pressed. */
export const Row = (props: Props): ReactElement => {
  const { lead, trail, children, pressed, now = false, whole = false, onClick } = props;
  return (
    <button
      type="button"
      aria-pressed={pressed}
      aria-current={now || undefined}
      onClick={onClick}
      {...stylex.props(styles.row, whole && styles.top, now && styles.now, pressed === true && styles.on)}
    >
      {lead}
      <span {...stylex.props(styles.words, !whole && styles.cut)}>{children}</span>
      {trail === undefined ? undefined : <span {...stylex.props(styles.trail)}>{trail}</span>}
    </button>
  );
};
