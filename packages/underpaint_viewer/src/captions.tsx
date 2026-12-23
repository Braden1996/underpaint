import { size, space } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import type { ReactElement } from "react";

import { sceneAt, shotAt } from "./find.ts";
import { useMoment } from "./player.ts";
import { useStudio } from "./studio.ts";

const styles = stylex.create({
  place: {
    position: "absolute",
    zIndex: 1,
    insetInline: space.s24,
    bottom: space.s16,
    textAlign: "center",
    textWrap: "balance",
    fontSize: size.read,
    lineHeight: "22px",
    fontWeight: 500,
    color: "#fff",
    textShadow: "0 0 3px rgb(0 0 0 / 0.95), 0 1px 8px rgb(0 0 0 / 0.8)",
    pointerEvents: "none",
  },
  who: { opacity: 0.75 },
});

/** The line that is spoken now, under the picture. */
export const Captions = (): ReactElement | undefined => {
  const { movie, player, captions } = useStudio();
  const now = useMoment(player, (time) =>
    shotAt(sceneAt(movie, time), time).deeds.findLast(
      ({ line, start, end = start + 1 }) => line !== undefined && time >= start && time < end + 0.25,
    ),
  );
  if (!captions || !now) return undefined;
  return (
    <p {...stylex.props(styles.place)}>
      <span {...stylex.props(styles.who)}>{`${now.who}: `}</span>
      {now.line}
    </p>
  );
};
