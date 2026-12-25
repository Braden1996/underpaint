import * as stylex from "@stylexjs/stylex";
import { type PointerEvent, type ReactElement, type ReactNode, useLayoutEffect, useRef, useState } from "react";

import { color, corner, leading, media, size, space } from "../tokens.stylex.ts";

/** Where a floating window sticks. */
export type Corner = "top-left" | "top-right" | "bottom-left" | "bottom-right";

export interface Seat {
  corner: Corner;
  /** Pixels across. Its height follows from its shape. */
  width: number;
}

const LEAST = 160;
/** The most of the place that it may cover. */
const MOST = 0.62;

const styles = stylex.create({
  root: {
    position: "absolute",
    zIndex: 3,
    borderRadius: corner.row,
    overflow: "hidden",
    backgroundColor: color.well,
    boxShadow: color.shadow,
    cursor: "grab",
    touchAction: "none",
    userSelect: "none",
  },
  held: { cursor: "grabbing" },
  size: (width: number, shape: number) => ({ width: `${width}px`, aspectRatio: String(shape) }),
  "top-left": { top: space.s12, left: space.s12 },
  "top-right": { top: space.s12, right: space.s12 },
  "bottom-left": { bottom: space.s12, left: space.s12 },
  "bottom-right": { bottom: space.s12, right: space.s12 },
  name: {
    position: "absolute",
    zIndex: 1,
    top: space.s6,
    left: space.s8,
    fontSize: size.note,
    lineHeight: leading.note,
    fontWeight: 600,
    color: "#fff",
    textShadow: "0 0 5px rgb(0 0 0 / 0.9)",
    pointerEvents: "none",
  },
  tools: {
    position: "absolute",
    zIndex: 1,
    top: space.s4,
    right: space.s4,
    display: "flex",
    gap: space.s2,
    opacity: { default: 0, ":is(section:hover > *, :focus-within)": 1, [media.finger]: 1 },
    transitionProperty: "opacity",
    transitionDuration: "120ms",
  },
  grip: { position: "absolute", zIndex: 2, width: "18px", height: "18px", touchAction: "none" },
  "grip-top-left": { right: 0, bottom: 0, cursor: "nwse-resize" },
  "grip-top-right": { left: 0, bottom: 0, cursor: "nesw-resize" },
  "grip-bottom-left": { right: 0, top: 0, cursor: "nesw-resize" },
  "grip-bottom-right": { left: 0, top: 0, cursor: "nwse-resize" },
});

interface Props {
  title: string;
  seat: Seat;
  onSeat: (seat: Seat) => void;
  /** Width over height. */
  shape: number;
  /** Small buttons that come with the pointer. */
  tools?: ReactNode;
  children: ReactNode;
}

const cornerOf = (box: DOMRect, place: DOMRect): Corner => {
  const down = box.top + box.height / 2 > place.top + place.height / 2 ? "bottom" : "top";
  const across = box.left + box.width / 2 > place.left + place.width / 2 ? "right" : "left";
  return `${down}-${across}`;
};

/** A small window over a picture. It can be dragged, and lands in the nearest corner. Its free corner makes it larger. */
export const Floating = ({ title, seat, onSeat, shape, tools, children }: Props): ReactElement => {
  const window = useRef<HTMLElement>(null);
  const from = useRef<{ x: number; y: number }>(undefined);
  /** Where it was let go, to glide home from there. */
  const left = useRef<DOMRect>(undefined);
  const [held, hold] = useState(false);
  useLayoutEffect(() => {
    const [box, was] = [window.current, left.current];
    if (!box || !was || held) return;
    left.current = undefined;
    const now = box.getBoundingClientRect();
    const away = `translate(${was.left - now.left}px, ${was.top - now.top}px)`;
    if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    box.animate([{ transform: away }, { transform: "none" }], {
      duration: 260,
      easing: "cubic-bezier(0.2, 0.9, 0.3, 1)",
    });
  });
  const drag = (event: PointerEvent): void => {
    if (!from.current || !window.current) return;
    const { x, y } = from.current;
    window.current.style.transform = `translate(${event.clientX - x}px, ${event.clientY - y}px)`;
  };
  const drop = (): void => {
    const [box, place] = [window.current, window.current?.parentElement];
    if (!from.current || !box || !place) return;
    from.current = undefined;
    left.current = box.getBoundingClientRect();
    box.style.transform = "";
    hold(false);
    onSeat({ ...seat, corner: cornerOf(left.current, place.getBoundingClientRect()) });
  };
  return (
    <section
      ref={window}
      aria-label={title}
      onPointerDown={(event) => {
        if (event.button !== 0 || (event.target instanceof Element && event.target.closest("button, [data-grip]")))
          return;
        event.currentTarget.setPointerCapture(event.pointerId);
        from.current = { x: event.clientX, y: event.clientY };
        hold(true);
      }}
      onPointerMove={drag}
      onPointerUp={drop}
      onPointerCancel={drop}
      {...stylex.props(styles.root, held && styles.held, styles.size(seat.width, shape), styles[seat.corner])}
    >
      <span {...stylex.props(styles.name)}>{title}</span>
      <span {...stylex.props(styles.tools)}>{tools}</span>
      {children}
      <Grip seat={seat} onSeat={onSeat} />
    </section>
  );
};

/** The corner that is free. A drag on it makes the window larger or smaller. */
const Grip = ({ seat, onSeat }: Pick<Props, "seat" | "onSeat">): ReactElement => {
  const from = useRef({ x: 0, width: 0 });
  const isRight = seat.corner.endsWith("right");
  return (
    <i
      data-grip
      onPointerDown={(event) => {
        event.stopPropagation();
        event.currentTarget.setPointerCapture(event.pointerId);
        from.current = { x: event.clientX, width: seat.width };
      }}
      onPointerMove={(event) => {
        if (!event.currentTarget.hasPointerCapture(event.pointerId)) return;
        const place = event.currentTarget.parentElement?.parentElement?.clientWidth ?? 800;
        const wider = (event.clientX - from.current.x) * (isRight ? -1 : 1);
        onSeat({ ...seat, width: Math.max(LEAST, Math.min(place * MOST, from.current.width + wider)) });
      }}
      {...stylex.props(styles.grip, styles[`grip-${seat.corner}`])}
    />
  );
};
