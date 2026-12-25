import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { color, corner } from "../tokens.stylex.ts";

const styles = stylex.create({
  dot: { flex: "none", width: "14px", height: "14px", borderRadius: corner.round },
  paint: (paint: string) => ({ backgroundColor: paint, boxShadow: `inset 0 0 0 1px ${color.edge}` }),
  shines: (paint: string) => ({ boxShadow: `0 0 8px 1px ${paint}` }),
});

/** A colour as it is. One that shines has light round it. */
export const Swatch = ({ colour, shines = false }: { colour: string; shines?: boolean }): ReactElement => (
  <i aria-hidden="true" {...stylex.props(styles.dot, styles.paint(colour), shines && styles.shines(colour))} />
);
