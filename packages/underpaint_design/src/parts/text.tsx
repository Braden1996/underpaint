import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { color, leading, size } from "../tokens.stylex.ts";

const styles = stylex.create({
  title: {
    fontSize: size.title,
    lineHeight: leading.title,
    fontWeight: 600,
    letterSpacing: "-0.014em",
    color: color.ink,
    textWrap: "balance",
  },
  read: { fontSize: size.read, lineHeight: leading.read, color: color.body, textWrap: "pretty" },
  body: { fontSize: size.text, lineHeight: "20px", color: color.body, textWrap: "pretty" },
  strong: { fontSize: size.text, lineHeight: leading.text, fontWeight: 500, color: color.ink, textWrap: "pretty" },
  note: { fontSize: size.small, lineHeight: leading.small, color: color.quiet, textWrap: "pretty" },
  time: {
    fontSize: size.note,
    lineHeight: leading.note,
    fontWeight: 450,
    fontVariantNumeric: "tabular-nums",
    color: color.quiet,
  },
  lines: (lines: number) => ({
    display: "-webkit-box",
    overflow: "hidden",
    WebkitBoxOrient: "vertical",
    WebkitLineClamp: lines,
  }),
  cut: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
});

export type Look = "title" | "read" | "body" | "strong" | "note" | "time";

interface Props {
  look?: Look;
  as?: "p" | "span" | "h1" | "h2" | "h3" | "time";
  /** On one line, with dots where it does not fit. */
  cut?: boolean;
  /** On at most this many lines, with dots after the last. */
  lines?: number;
  children: ReactNode;
}

export const Text = ({ look = "body", as: Tag = "p", cut = false, lines, children }: Props): ReactElement => (
  <Tag {...stylex.props(styles[look], cut && styles.cut, lines !== undefined && styles.lines(lines))}>{children}</Tag>
);
