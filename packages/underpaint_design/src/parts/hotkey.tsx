import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { color, corner, leading, size, space, type } from "../tokens.stylex.ts";

const styles = stylex.create({
  key: {
    paddingInline: space.s4,
    borderRadius: corner.small,
    backgroundColor: color.chosen,
    color: color.quiet,
    fontFamily: type.text,
    fontSize: size.note,
    lineHeight: leading.note,
  },
});

export const Hotkey = ({ children }: { children: string }): ReactElement => (
  <kbd {...stylex.props(styles.key)}>{children}</kbd>
);
