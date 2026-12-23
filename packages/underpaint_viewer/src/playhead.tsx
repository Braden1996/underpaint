import { color, corner } from "@underpaint/design/tokens.stylex.ts";
import * as stylex from "@stylexjs/stylex";
import { type ReactElement, useEffect, useRef } from "react";

import { useStudio } from "./studio.ts";

const styles = stylex.create({
  line: {
    position: "absolute",
    zIndex: 1,
    top: 0,
    bottom: 0,
    left: 0,
    width: "1px",
    marginLeft: "-0.5px",
    backgroundColor: color.ink,
    pointerEvents: "none",
  },
  grip: {
    position: "absolute",
    top: "3px",
    left: "50%",
    width: "9px",
    height: "14px",
    translate: "-50% 0",
    borderRadius: corner.small,
    borderBottomLeftRadius: "5px",
    borderBottomRightRadius: "5px",
    backgroundColor: color.ink,
  },
});

/** The white line at the second of the clock. It moves without drawing anything else again. */
export const Playhead = ({ from, to }: { from: number; to: number }): ReactElement => {
  const { player } = useStudio();
  const line = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const move = (): void => {
      const share = (player.time - from) / (to - from);
      if (!line.current) return;
      line.current.style.left = `${share * 100}%`;
      line.current.style.visibility = share >= 0 && share <= 1 ? "visible" : "hidden";
    };
    move();
    return player.watch(move);
  }, [player, from, to]);
  return (
    <div ref={line} {...stylex.props(styles.line)}>
      <span {...stylex.props(styles.grip)} />
    </div>
  );
};
