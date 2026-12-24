import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useLayoutEffect, useRef, useState } from "react";

import { color, motion } from "../tokens.stylex.ts";

const styles = stylex.create({
  root: { position: "relative", display: "flex", flexDirection: "column", flex: "1", minHeight: 0 },
  box: { flex: "1", minHeight: 0, overflowY: "auto", overscrollBehavior: "contain", scrollbarWidth: "none" },
  bar: { scrollbarWidth: "thin" },
  veil: {
    position: "absolute",
    zIndex: 6,
    insetInline: 0,
    pointerEvents: "none",
    opacity: 0,
    transitionProperty: "opacity",
    transitionDuration: motion.calm,
  },
  top: { top: 0 },
  /** The same veil, upside down. */
  bottom: { bottom: 0, rotate: "180deg" },
  /** Two veils: the lower one hardly blurs, the upper one more, so that what scrolls away melts. */
  soft: {
    height: "36px",
    backdropFilter: "blur(1.5px)",
    maskImage: "linear-gradient(to bottom, #000 40%, transparent)",
  },
  deep: {
    height: "22px",
    backdropFilter: "blur(5px)",
    maskImage: "linear-gradient(to bottom, #000 30%, transparent)",
  },
  tint: (ground: string) => ({
    height: "36px",
    backgroundImage: `linear-gradient(to bottom, ${ground}, color-mix(in oklab, ${ground} 60%, transparent) 45%, transparent)`,
  }),
  seen: { opacity: 1 },
});

interface Props {
  /** What it scrolls over: the sheet of the page, the frame round it, or what floats over both. */
  over?: "sheet" | "frame" | "float" | "card";
  /** Shows a thin bar, for long pages to read. */
  bar?: boolean;
  /** Told how high everything in it is, whenever that changes. */
  onHeight?: ((height: number) => void) | undefined;
  /**
   * The ends at which a line divides it from what comes next. What scrolls goes straight into that line: it says where the
   * page is cut, so there is no fade, and no room may be left between the two.
   */
  lines?: Ends;
  children: ReactNode;
}

type End = "top" | "bottom";
export type Ends = readonly End[];

const NONE: Ends = [];

/** Scrolls what is in it. Where no line cuts it, whatever goes out at the top or at the bottom fades and blurs away. */
export const Scroll = ({ over = "sheet", bar = false, onHeight, lines = NONE, children }: Props): ReactElement => {
  const box = useRef<HTMLDivElement>(null);
  const inside = useRef<HTMLDivElement>(null);
  const [above, rise] = useState(false);
  const [below, sink] = useState(false);
  const look = (): void => {
    const { current: place } = box;
    if (!place) return;
    rise(place.scrollTop > 2);
    sink(place.scrollTop + place.clientHeight < place.scrollHeight - 2);
  };
  useLayoutEffect(() => {
    const sizes = new ResizeObserver(() => {
      if (inside.current) onHeight?.(inside.current.offsetHeight);
      look();
    });
    for (const one of [box.current, inside.current]) if (one) sizes.observe(one);
    return () => {
      sizes.disconnect();
    };
  }, [onHeight]);
  return (
    <div {...stylex.props(styles.root)}>
      <div ref={box} onScroll={look} {...stylex.props(styles.box, bar && styles.bar)}>
        <div ref={inside}>{children}</div>
      </div>
      {lines.includes("top") ? undefined : <Veil side="top" over={over} seen={above} />}
      {lines.includes("bottom") ? undefined : <Veil side="bottom" over={over} seen={below} />}
    </div>
  );
};

const Veil = (props: { side: End; over: NonNullable<Props["over"]>; seen: boolean }): ReactElement => {
  const all = [styles.veil, styles[props.side], props.seen && styles.seen];
  return (
    <>
      <i {...stylex.props(all, styles.soft)} />
      <i {...stylex.props(all, styles.deep)} />
      <i {...stylex.props(all, styles.tint(color[props.over]))} />
    </>
  );
};
