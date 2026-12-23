import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { color, corner, media, size, space, type } from "../tokens.stylex.ts";

const styles = stylex.create({
  keys: { display: { default: "inline-flex", [media.finger]: "none" }, gap: space.s2, flex: "none" },
  key: {
    display: "inline-grid",
    placeItems: "center",
    minWidth: "17px",
    height: "17px",
    paddingInline: space.s4,
    color: color.quiet,
    fontFamily: type.text,
    fontSize: size.note,
    lineHeight: "1",
  },
  boxed: { borderRadius: corner.small, boxShadow: `inset 0 0 0 0.5px ${color.edge}` },
});

/** The keys that do the same, with a space between keys that are pressed together: "⌘ K". */
export const Hotkey = ({ children, boxed = false }: { children: string; boxed?: boolean }): ReactElement => (
  <span {...stylex.props(styles.keys)}>
    {children.split(" ").map((key) => (
      <kbd key={key} {...stylex.props(styles.key, boxed && styles.boxed)}>
        {key}
      </kbd>
    ))}
  </span>
);
