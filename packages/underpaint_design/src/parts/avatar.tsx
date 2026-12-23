import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { color, corner } from "../tokens.stylex.ts";

const styles = stylex.create({
  face: {
    display: "grid",
    placeItems: "center",
    flex: "none",
    borderRadius: corner.round,
    overflow: "hidden",
    lineHeight: 1,
    fontWeight: 600,
    letterSpacing: 0,
  },
  tint: (hue: number) => ({
    backgroundColor: `oklch(${color.personFill} ${hue})`,
    color: `oklch(${color.personInk} ${hue})`,
  }),
  wide: (width: number) => ({ width: `${width}px`, height: `${width}px`, fontSize: `${Math.round(width * 0.52)}px` }),
  picture: {
    width: "100%",
    height: "100%",
    objectFit: "cover",
    objectPosition: "50% 0",
    scale: "3.4",
    transformOrigin: "50% 3%",
  },
  stack: { display: "inline-flex", alignItems: "center", flex: "none" },
  over: { marginLeft: "-5px" },
  cut: { boxShadow: `0 0 0 1.5px ${color.sheet}`, borderRadius: corner.round },
});

export interface Face {
  name: string;
  /** The hue of this person everywhere on the desk. */
  hue: number;
  /** A picture from head to foot. The avatar shows its face. */
  picture?: string | undefined;
}

/** A face, or the first letter of the name in the colour of the person. */
export const Avatar = ({ name, hue, picture, width = 18 }: Face & { width?: number }): ReactElement => (
  <span {...stylex.props(styles.face, styles.wide(width), styles.tint(hue))}>
    {picture === undefined ? name.charAt(0) : <img src={picture} alt="" {...stylex.props(styles.picture)} />}
  </span>
);

/** A few people in the room of one, each cut out of the next. */
export const Avatars = ({ of, width = 18 }: { of: readonly Face[]; width?: number }): ReactElement => (
  <span role="img" aria-label={of.map(({ name }) => name).join(", ")} {...stylex.props(styles.stack)}>
    {of.map((face, at) => (
      <span key={face.name} {...stylex.props(styles.cut, at > 0 && styles.over)}>
        <Avatar {...face} width={width} />
      </span>
    ))}
  </span>
);
