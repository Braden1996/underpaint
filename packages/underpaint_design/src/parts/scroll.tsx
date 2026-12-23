import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, type UIEvent, useState } from "react";

import { color, motion } from "../tokens.stylex.ts";

const styles = stylex.create({
  root: { position: "relative", display: "flex", flexDirection: "column", flex: "1", minHeight: 0 },
  box: { flex: "1", minHeight: 0, overflowY: "auto", overscrollBehavior: "contain", scrollbarWidth: "none" },
  bar: { scrollbarWidth: "thin" },
  veil: {
    position: "absolute",
    zIndex: 6,
    top: 0,
    insetInline: 0,
    pointerEvents: "none",
    opacity: 0,
    transitionProperty: "opacity",
    transitionDuration: motion.calm,
  },
  /** Two veils: the lower one hardly blurs, the upper one more, so that what scrolls away melts. */
  soft: {
    height: "36px",
    backdropFilter: "blur(1.5px)",
    maskImage: "linear-gradient(to bottom, #000 40%, transparent)",
  },
  deep: {
    height: "22px",
    backdropFilter: "blur(5px)",
    maskImage: "linear-gradient(to bottom, #000 30%, transparent)",
  },
  tint: (ground: string) => ({
    height: "36px",
    backgroundImage: `linear-gradient(to bottom, ${ground}, color-mix(in oklab, ${ground} 60%, transparent) 45%, transparent)`,
  }),
  seen: { opacity: 1 },
});

interface Props {
  /** What it scrolls over: the sheet of the page, or the frame round it. */
  over?: "sheet" | "frame";
  /** Shows a thin bar, for long pages to read. */
  bar?: boolean;
  children: ReactNode;
}

/** Scrolls what is in it. Whatever goes out at the top fades and blurs away, and nothing is cut. */
export const Scroll = ({ over = "sheet", bar = false, children }: Props): ReactElement => {
  const [away, turn] = useState(false);
  const seen = away && styles.seen;
  return (
    <div {...stylex.props(styles.root)}>
      <div
        onScroll={(event: UIEvent) => {
          turn(event.currentTarget.scrollTop > 2);
        }}
        {...stylex.props(styles.box, bar && styles.bar)}
      >
        {children}
      </div>
      <i {...stylex.props(styles.veil, styles.soft, seen)} />
      <i {...stylex.props(styles.veil, styles.deep, seen)} />
      <i {...stylex.props(styles.veil, styles.tint(color[over]), seen)} />
    </div>
  );
};
