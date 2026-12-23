import * as stylex from "@stylexjs/stylex";
import { type ReactElement, type ReactNode, useLayoutEffect, useRef } from "react";

import { space } from "../tokens.stylex.ts";

const styles = stylex.create({
  root: { display: "flex", flexWrap: "wrap", gap: space.s8 },
  /** As wide as its pictures ask for, and more where the line has room left. */
  item: (count: number, least: number) => ({
    flex: `${count} ${count} ${count * least + (count - 1) * 6 + 12}px`,
    maxWidth: `min(100%, ${Math.round(count * least * 2.2)}px)`,
  }),
});

/**
 * Cards of different widths in lines that are full to the edge, in their own order. When their size changes, a card that
 * lands on another line glides there.
 */
export const Flow = ({ least, children }: { least: number; children: ReactNode }): ReactElement => {
  const root = useRef<HTMLDivElement>(null);
  const places = useRef(new Map<Element, { x: number; y: number }>());
  useLayoutEffect(() => {
    const isStill = matchMedia("(prefers-reduced-motion: reduce)").matches;
    const next = new Map<Element, { x: number; y: number }>();
    for (const card of root.current?.children ?? []) {
      if (!(card instanceof HTMLElement)) continue;
      const now = { x: card.offsetLeft, y: card.offsetTop };
      const last = places.current.get(card);
      next.set(card, now);
      if (isStill || !last || last.y === now.y) continue;
      card.animate([{ translate: `${last.x - now.x}px ${last.y - now.y}px` }, { translate: "0 0" }], {
        duration: 220,
        easing: "cubic-bezier(0.25, 0.46, 0.45, 0.94)",
      });
    }
    places.current = next;
  }, [least]);
  return (
    <div ref={root} {...stylex.props(styles.root)}>
      {children}
    </div>
  );
};

/** One card of so many pictures. */
export const FlowItem = (props: { count: number; least: number; children: ReactNode }): ReactElement => (
  <div {...stylex.props(styles.item(props.count, props.least))}>{props.children}</div>
);
