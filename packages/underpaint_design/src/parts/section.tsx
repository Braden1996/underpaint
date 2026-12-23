import * as stylex from "@stylexjs/stylex";
import type { ReactElement, ReactNode } from "react";

import { color, leading, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  section: { paddingBlock: space.s8, paddingInline: space.s8 },
  head: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    minHeight: "24px",
    paddingInline: space.s8,
    fontSize: size.note,
    lineHeight: leading.note,
    fontWeight: 500,
    color: color.quiet,
  },
  inset: { paddingInline: space.s8 },
  facts: {
    display: "grid",
    gridTemplateColumns: "88px 1fr",
    rowGap: space.s6,
    margin: 0,
    paddingInline: space.s8,
    paddingBlock: space.s4,
    fontSize: size.text,
    lineHeight: leading.text,
  },
  name: { color: color.quiet },
  value: { margin: 0, color: color.ink },
});

interface Props {
  title?: string;
  aside?: ReactNode;
  children: ReactNode;
}

/** A part of a side panel, with its name above it. */
export const Section = ({ title, aside, children }: Props): ReactElement => (
  <section aria-label={title} {...stylex.props(styles.section)}>
    {title === undefined ? undefined : (
      <h3 {...stylex.props(styles.head)}>
        {title}
        {aside}
      </h3>
    )}
    {children}
  </section>
);

/** Words in a section, in line with its rows. */
export const Inset = ({ children }: { children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.inset)}>{children}</div>
);

/** Names and their values. A value that is not there leaves no line. */
export const Facts = ({ facts }: { facts: readonly (readonly [string, string | undefined])[] }): ReactElement => (
  <dl {...stylex.props(styles.facts)}>
    {facts
      .filter(([, value]) => value !== undefined)
      .map(([name, value]) => (
        <div key={name} style={{ display: "contents" }}>
          <dt {...stylex.props(styles.name)}>{name}</dt>
          <dd {...stylex.props(styles.value)}>{value}</dd>
        </div>
      ))}
  </dl>
);
