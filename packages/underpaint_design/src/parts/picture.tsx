import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { color, corner, leading, size } from "../tokens.stylex.ts";

const styles = stylex.create({
  picture: { objectFit: "cover", width: "100%", height: "100%" },
  round: { flex: "none", borderRadius: corner.round, overflow: "hidden" },
  letter: {
    display: "grid",
    placeItems: "center",
    fontSize: size.note,
    lineHeight: leading.note,
    fontWeight: 600,
  },
  tint: (hue: number) => ({
    backgroundColor: `oklch(${color.personFill} ${hue})`,
    color: `oklch(${color.personInk} ${hue})`,
  }),
  ring: (hue: number) => ({ boxShadow: `0 0 0 1.5px oklch(${color.personInk} ${hue})` }),
  wide: (width: number) => ({ width: `${width}px`, height: `${width}px` }),
});

interface Props {
  name: string;
  /** The hue of this person everywhere on the desk. */
  hue: number;
  picture?: string | undefined;
  width?: number;
}

/** A face, or the first letter of the name in the colour of the person. */
export const Avatar = ({ name, hue, picture, width = 20 }: Props): ReactElement => (
  <span {...stylex.props(styles.round, styles.letter, styles.wide(width), styles.tint(hue), styles.ring(hue))}>
    {picture === undefined ? (
      name.charAt(0)
    ) : (
      <img
        src={picture}
        alt=""
        {...stylex.props(styles.picture)}
        style={{ objectPosition: "50% 0", scale: "2.3", transformOrigin: "50% 9%" }}
      />
    )}
  </span>
);
