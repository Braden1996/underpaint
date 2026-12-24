import * as stylex from "@stylexjs/stylex";
import { createContext, type ReactElement, type ReactNode, use, useLayoutEffect, useRef, useState } from "react";

import { color, corner, leading, size, space } from "../tokens.stylex.ts";

/** Rows of a list that stand over each other on a shelf. The next one begins a new column. */
export const ROWS = 6;
/** The least width of a column, in pixels. */
const LEAST = 232;
/** Between two columns. It is the same inside a card and between two cards, so that every column stands in one grid. */
const GAP = 8;
const SIDE = 16;
/** How much of the next column looks in at the right edge, so that everybody sees that there is more. */
const PEEK = 0.38;
/** The height of the head of a card, and of what is under it. */
const HEAD = 34;
const BODY = 182;

const styles = stylex.create({
  root: {
    display: "flex",
    gap: `${GAP}px`,
    flex: "none",
    overflowX: "auto",
    overflowY: "hidden",
    overscrollBehavior: "contain",
    scrollbarWidth: "none",
    paddingInline: `${SIDE}px`,
    paddingBottom: space.s16,
    paddingTop: "1px",
    scrollPaddingInline: `${SIDE}px`,
    scrollSnapType: "x proximity",
  },
  card: (width: number) => ({
    display: "flex",
    flexDirection: "column",
    flexGrow: 1,
    flexShrink: 0,
    flexBasis: `${width}px`,
    maxWidth: "none",
    height: `${HEAD + BODY}px`,
    borderRadius: corner.row,
    backgroundColor: color.card,
    boxShadow: color.lift,
    overflow: "hidden",
    scrollSnapAlign: "start",
  }),
  head: {
    display: "flex",
    alignItems: "center",
    justifyContent: "space-between",
    flex: "none",
    height: `${HEAD}px`,
    paddingInline: space.s12,
    fontSize: size.small,
    lineHeight: leading.small,
    fontWeight: 500,
    color: color.quiet,
    whiteSpace: "nowrap",
  },
  body: { flex: "1", minHeight: 0, overflow: "hidden" },
});

/** How wide a column is now, or nothing when there is no shelf round it. */
const Column = createContext<number | undefined>(undefined);

/** Whether this stands on a shelf. A card and what is in it then flow to the right, and never down. */
export const useShelf = (): boolean => use(Column) !== undefined;

/** Columns that so many rows need. */
export const across = (rows: number, each = ROWS): number => Math.max(1, Math.ceil(rows / each));

/**
 * Cards beside each other under a picture. It is always as high, and goes on to the right: with a trackpad, or with the
 * wheel of a mouse. Its columns are as wide as it takes for a part of the next one to look in.
 */
export const Root = ({ label, children }: { label: string; children: ReactNode }): ReactElement => {
  const box = useRef<HTMLDivElement>(null);
  const [wide, find] = useState(LEAST);
  useLayoutEffect(() => {
    const { current: place } = box;
    if (!place) return undefined;
    const sizes = new ResizeObserver(() => {
      const room = place.clientWidth - SIDE;
      const whole = Math.max(1, Math.floor(room / (LEAST + GAP) - PEEK));
      find(Math.floor((room - whole * GAP) / (whole + PEEK)));
    });
    sizes.observe(place);
    // React listens to the wheel without the right to stop it.
    const turn = (event: WheelEvent): void => {
      if (event.ctrlKey || Math.abs(event.deltaX) >= Math.abs(event.deltaY)) return;
      if (place.scrollWidth <= place.clientWidth) return;
      event.preventDefault();
      place.scrollLeft += event.deltaY;
    };
    place.addEventListener("wheel", turn, { passive: false });
    return () => {
      sizes.disconnect();
      place.removeEventListener("wheel", turn);
    };
  }, []);
  return (
    <Column value={wide}>
      <div ref={box} role="group" aria-label={label} {...stylex.props(styles.root)}>
        {children}
      </div>
    </Column>
  );
};

interface CardProps {
  title: string;
  end?: ReactNode;
  /** Columns that it takes. */
  span: number;
  children: ReactNode;
}

/** A card on a shelf, as wide as its columns. */
export const Card = ({ title, end, span, children }: CardProps): ReactElement => {
  const wide = use(Column) ?? LEAST;
  return (
    <section aria-label={title} {...stylex.props(styles.card(span * wide + (span - 1) * GAP))}>
      <h3 {...stylex.props(styles.head)}>
        {title}
        {end}
      </h3>
      <div {...stylex.props(styles.body)}>{children}</div>
    </section>
  );
};
