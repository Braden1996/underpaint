import * as stylex from "@stylexjs/stylex";

import { color, corner, media, motion, space } from "../tokens.stylex.ts";

/** What floats over the desk: a menu, a card under the pointer, the search. */
export const surface = stylex.create({
  above: { zIndex: 40, outline: "none" },
  popup: {
    borderRadius: corner.float,
    backgroundColor: color.float,
    boxShadow: color.shadow,
    color: color.body,
    outline: "none",
    transformOrigin: "var(--transform-origin)",
    transitionProperty: "opacity, scale",
    transitionDuration: { default: "120ms", [media.still]: "0ms" },
    transitionTimingFunction: motion.out,
    opacity: { default: 1, ":is([data-starting-style], [data-ending-style])": 0 },
    scale: { default: "1", ":is([data-starting-style], [data-ending-style])": "0.97" },
  },
  padded: { padding: space.s12 },
});
