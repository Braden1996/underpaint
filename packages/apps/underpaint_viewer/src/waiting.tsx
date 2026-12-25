import { Ring, Text } from "@underpaint/design";
import { color, corner, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

const late = stylex.keyframes({ from: { opacity: 0 }, to: { opacity: 1 } });

const styles = stylex.create({
  /** Over the outline, which stays until the film is there. */
  root: { position: "fixed", zIndex: 101, inset: 0, display: "grid", placeItems: "center", padding: space.s24 },
  /** A movie that opens at once says nothing. */
  line: {
    display: "flex",
    alignItems: "center",
    gap: space.s8,
    height: "32px",
    paddingLeft: space.s8,
    paddingRight: space.s12,
    borderRadius: corner.round,
    color: color.ink,
    backgroundColor: color.float,
    boxShadow: color.shadow,
    animationName: late,
    animationDuration: "240ms",
    animationDelay: "700ms",
    animationFillMode: "backwards",
  },
  fault: {
    display: "grid",
    justifyItems: "start",
    gap: space.s12,
    maxWidth: "560px",
    maxHeight: "70vh",
    overflowY: "auto",
    padding: space.s24,
    borderRadius: corner.sheet,
    backgroundColor: color.card,
    boxShadow: color.shadow,
    whiteSpace: "pre-wrap",
    userSelect: "text",
  },
});

/** Says how far a movie is that takes its time. */
export const Waiting = ({ share, children }: { share: number; children: string }): ReactElement => (
  <div data-tauri-drag-region="deep" {...stylex.props(styles.root)}>
    <span role="status" {...stylex.props(styles.line)}>
      <Ring share={share} />
      <Text look="note">{children}</Text>
    </span>
  </div>
);

/** Says why there is no film, and what can be done. */
export const Wrong = ({ words, children }: { words: string; children?: ReactNode }): ReactElement => (
  <div data-tauri-drag-region="deep" {...stylex.props(styles.root)}>
    <div role="alert" {...stylex.props(styles.fault)}>
      <Text look="strong" as="h1">
        This movie did not open
      </Text>
      <Text>{words}</Text>
      {children}
    </div>
  </div>
);
