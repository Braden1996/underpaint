import * as stylex from "@stylexjs/stylex";
import { createContext, type ReactElement, type ReactNode, use } from "react";

import { useShelf } from "./shelf.tsx";
import { color, control, leading, size, space } from "../tokens.stylex.ts";

const styles = stylex.create({
  list: { display: "flex", flexDirection: "column", margin: 0, paddingInline: space.s12, paddingBottom: space.s8 },
  flow: {
    display: "grid",
    gridAutoFlow: "column",
    gridTemplateRows: "repeat(5, 32px)",
    gridAutoColumns: "minmax(0, 1fr)",
    columnGap: space.s8,
  },
  bar: { display: "flex", flexWrap: "wrap", columnGap: space.s24, rowGap: space.s12, margin: 0 },
  line: { display: "grid", gridTemplateColumns: "84px 1fr", alignItems: "center", minHeight: control.item },
  pair: { display: "flex", flexDirection: "column", alignItems: "flex-start", gap: space.s8 },
  name: { fontSize: size.small, lineHeight: leading.small, fontWeight: 450, color: color.quiet },
  value: { display: "flex", alignItems: "center", gap: space.s6, margin: 0, color: color.body },
});

/** Attributes that stand in one column of a shelf. */
export const EACH = 5;

type Look = "list" | "bar";

const Laid = createContext<Look>("list");

/** The attributes of a thing: in a list with names at the left, or in a bar with names above. */
export const Root = ({ look = "list", children }: { look?: Look; children: ReactNode }): ReactElement => (
  <Laid value={look}>
    <dl {...stylex.props(styles[look], useShelf() && look === "list" && styles.flow)}>{children}</dl>
  </Laid>
);

/** One attribute. */
export const Item = ({ name, children }: { name: string; children: ReactNode }): ReactElement => (
  <div {...stylex.props(use(Laid) === "bar" ? styles.pair : styles.line)}>
    <dt {...stylex.props(styles.name)}>{name}</dt>
    <dd {...stylex.props(styles.value)}>{children}</dd>
  </div>
);
