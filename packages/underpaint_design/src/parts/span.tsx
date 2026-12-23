import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { color, corner } from "../tokens.stylex.ts";

const styles = stylex.create({
  root: { display: "block", position: "relative", height: "6px", width: "100%", flex: "none" },
  ground: { position: "absolute", insetInline: 0, top: "2px", height: "2px", borderRadius: corner.round },
  dull: { backgroundColor: color.edge },
  part: { position: "absolute", top: "1px", height: "4px", minWidth: "3px", borderRadius: corner.round },
  loud: { top: 0, height: "6px" },
  at: (from: number, wide: number) => ({ left: `${from * 100}%`, width: `${wide * 100}%` }),
  hue: (hue: number) => ({ backgroundColor: `oklch(${color.personInk} ${hue} / 0.55)` }),
  bright: (hue: number) => ({ backgroundColor: `oklch(${color.personInk} ${hue})` }),
  plain: { backgroundColor: color.quiet },
  mark: {
    position: "absolute",
    top: 0,
    width: "6px",
    height: "6px",
    marginLeft: "-3px",
    rotate: "45deg",
    borderRadius: "1px",
    backgroundColor: color.key,
  },
  markAt: (at: number) => ({ left: `${at * 100}%` }),
});

/** A short stretch of film as a line, with parts of it filled. */
export const Root = ({ label, children }: { label: string; children: ReactNode }): ReactElement => (
  <span role="img" aria-label={label} {...stylex.props(styles.root)}>
    <i {...stylex.props(styles.ground, styles.dull)} />
    {children}
  </span>
);

interface PartProps {
  /** From 0 to 1. */
  from: number;
  to: number;
  /** The colour of a person. Without it the part is grey. */
  hue?: number | undefined;
  /** Higher and brighter, for what is spoken. */
  loud?: boolean;
}

export const Part = ({ from, to, hue, loud = false }: PartProps): ReactElement => (
  <i
    {...stylex.props(
      styles.part,
      loud && styles.loud,
      styles.at(from, to - from),
      hue === undefined ? styles.plain : loud ? styles.bright(hue) : styles.hue(hue),
    )}
  />
);

/** A key frame on the line. */
export const Mark = ({ at }: { at: number }): ReactElement => <i {...stylex.props(styles.mark, styles.markAt(at))} />;
