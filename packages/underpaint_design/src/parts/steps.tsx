import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { color, leading, size, space } from "../tokens.stylex.ts";
import { IconButton } from "./button.tsx";

const styles = stylex.create({
  root: { display: "inline-flex", alignItems: "center", gap: space.s2, flex: "none" },
  count: {
    paddingRight: space.s6,
    fontSize: size.small,
    lineHeight: leading.small,
    fontVariantNumeric: "tabular-nums",
    whiteSpace: "nowrap",
    color: color.quiet,
  },
  here: { color: color.body, fontWeight: 500 },
});

interface Props {
  /** What it goes through, as in "Next shot". */
  of: string;
  /** Which one this is, from 1. */
  at: number;
  count: number;
  /** The keys that do the same: back, and on. */
  hotkeys?: readonly [string, string];
  onStep: (way: 1 | -1) => void;
}

/** Which one of a row this is, and the ways to the one before and the next. */
export const Steps = ({ of, at, count, hotkeys, onStep }: Props): ReactElement => (
  <span {...stylex.props(styles.root)}>
    <span {...stylex.props(styles.count)}>
      <span {...stylex.props(styles.here)}>{at}</span>
      {` / ${count}`}
    </span>
    <IconButton
      icon="back"
      label={`${of} before`}
      {...(hotkeys ? { hotkey: hotkeys[0] } : {})}
      disabled={at <= 1}
      onClick={() => {
        onStep(-1);
      }}
    />
    <IconButton
      icon="forward"
      label={`Next ${of.toLowerCase()}`}
      {...(hotkeys ? { hotkey: hotkeys[1] } : {})}
      disabled={at >= count}
      onClick={() => {
        onStep(1);
      }}
    />
  </span>
);
