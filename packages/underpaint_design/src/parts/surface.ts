import * as stylex from "@stylexjs/stylex";

import { color, corner, motion, space } from "../tokens.stylex.ts";

/** What floats over the desk: a menu, a note, the search. */
export const surface = stylex.create({
  above: { zIndex: 40 },
  popup: {
    padding: space.s4,
    borderRadius: corner.sheet,
    backgroundColor: color.float,
    boxShadow: color.shadow,
    color: color.body,
    outline: "none",
    transformOrigin: "var(--transform-origin)",
    transitionProperty: "opacity, scale",
    transitionDuration: motion.quick,
    transitionTimingFunction: motion.out,
    opacity: { default: 1, ":is([data-starting-style], [data-ending-style])": 0 },
    scale: { default: "1", ":is([data-starting-style], [data-ending-style])": "0.98" },
  },
});
