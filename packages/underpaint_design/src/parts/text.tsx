import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { color, leading, size, type } from "../tokens.stylex.ts";

const styles = stylex.create({
  title: {
    fontSize: size.title,
    lineHeight: leading.title,
    fontWeight: 600,
    letterSpacing: "-0.012em",
    color: color.ink,
  },
  head: { fontSize: size.head, lineHeight: leading.head, fontWeight: 600, color: color.ink },
  body: { fontSize: size.text, lineHeight: leading.text, color: color.body, textWrap: "pretty" },
  strong: { fontSize: size.text, lineHeight: leading.text, fontWeight: 500, color: color.ink, textWrap: "pretty" },
  note: { fontSize: size.note, lineHeight: leading.note, color: color.quiet },
  time: {
    fontFamily: type.mono,
    fontSize: size.note,
    lineHeight: leading.note,
    fontVariantNumeric: "tabular-nums",
    color: color.quiet,
  },
  cut: { overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" },
});

export type Look = "title" | "head" | "body" | "strong" | "note" | "time";

interface Props {
  look?: Look;
  as?: "p" | "span" | "h1" | "h2" | "h3" | "time";
  /** On one line, with dots where it does not fit. */
  cut?: boolean;
  children: ReactNode;
}

export const Text = ({ look = "body", as: Tag = "p", cut = false, children }: Props): ReactElement => (
  <Tag {...stylex.props(styles[look], cut && styles.cut)}>{children}</Tag>
);
