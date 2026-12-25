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
  notice: {
    display: "grid",
    gap: space.s8,
    width: "min(440px, 100%)",
    maxHeight: "70vh",
    padding: space.s24,
    borderRadius: corner.sheet,
    backgroundColor: color.card,
    boxShadow: color.shadow,
  },
  words: { overflowY: "auto", whiteSpace: "pre-wrap", overflowWrap: "anywhere", userSelect: "text", cursor: "auto" },
  ways: { display: "flex", justifyContent: "flex-end", gap: space.s8, paddingTop: space.s12 },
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

interface NoticeProps {
  title: string;
  words: string;
  /** What can be done about it, the likeliest last. */
  children?: ReactNode;
}

/** Stands where the film would be: what is wrong, or what somebody has to say first. */
export const Notice = ({ title, words, children }: NoticeProps): ReactElement => (
  <div data-tauri-drag-region="deep" {...stylex.props(styles.root)}>
    <div role="alert" {...stylex.props(styles.notice)}>
      <Text look="strong" as="h1">
        {title}
      </Text>
      <div {...stylex.props(styles.words)}>
        <Text>{words}</Text>
      </div>
      {children === undefined ? undefined : <div {...stylex.props(styles.ways)}>{children}</div>}
    </div>
  </div>
);
