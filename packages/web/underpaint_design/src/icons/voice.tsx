import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { corner, media } from "../tokens.stylex.ts";

const speak = stylex.keyframes({ "0%, 100%": { scale: "1 0.35" }, "50%": { scale: "1 1" } });

const styles = stylex.create({
  root: { display: "inline-flex", alignItems: "center", gap: "1.5px", flex: "none", width: "12px", height: "12px" },
  bar: {
    width: "2.5px",
    height: "100%",
    borderRadius: corner.round,
    backgroundColor: "currentColor",
    animationName: { default: speak, [media.still]: "none" },
    animationDuration: "0.7s",
    animationIterationCount: "infinite",
    animationTimingFunction: "ease-in-out",
  },
  second: { animationDelay: "-0.45s" },
  third: { animationDelay: "-0.2s" },
});

/** Somebody is speaking now. */
export const Voice = ({ label = "Speaking" }: { label?: string }): ReactElement => (
  <span role="img" aria-label={label} {...stylex.props(styles.root)}>
    <i {...stylex.props(styles.bar)} />
    <i {...stylex.props(styles.bar, styles.second)} />
    <i {...stylex.props(styles.bar, styles.third)} />
  </span>
);
