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
  /** On the whole screen they grow with the picture. */
  large: { bottom: "5%", fontSize: "clamp(16px, 2cqw, 36px)", lineHeight: 1.35 },
  who: { opacity: 0.75 },
  small: { fontSize: "0.8em", lineHeight: 1.4 },
  heard: { fontSize: size.text, lineHeight: "20px", opacity: 0.85 },
});

/** Sounds that can be read at once. */
const MOST = 2;

/** The line that is spoken now and the sounds that begin, under the picture. */
export const Captions = ({ large = false }: { large?: boolean }): ReactElement | undefined => {
  const { movie, player, captions } = useStudio();
  const now = useMoment(player, (time) =>
    shotAt(sceneAt(movie, time), time).deeds.findLast(
      ({ line, start, end = start + 1 }) => line !== undefined && time >= start && time < end + 0.25,
    ),
  );
  const heard = useMoment(player, (time) =>
    sceneAt(movie, time)
      .sounds.flatMap(({ caption, start, read }) =>
        caption !== undefined && time >= start && time < read ? [caption] : [],
      )
      .slice(-MOST)
      .join(", "),
  );
  if (!captions || (!now && heard === "")) return undefined;
  return (
    <div {...stylex.props(styles.place, large && styles.large)}>
      {heard === "" ? undefined : <p {...stylex.props(styles.heard, large && styles.small)}>{`[${heard}]`}</p>}
      {now ? (
        <p>
          <span {...stylex.props(styles.who)}>{`${now.who}: `}</span>
          {now.line}
        </p>
      ) : undefined}
    </div>
  );
};
