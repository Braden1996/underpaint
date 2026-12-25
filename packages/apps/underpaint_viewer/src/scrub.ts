import { type PointerEvent, type RefObject, useMemo, useRef } from "react";

import { type Snapped, snap } from "./snap.ts";
import type { Stretch } from "./player.ts";
import { useStudio } from "./studio.ts";

/** Pixels from which a key frame pulls the line to itself. */
const PULL = 7;

interface Scrubs {
  /** Goes on a thin line over the film, which shows where a press would land. It is on a key frame when `data-on-key` is set. */
  ghost: RefObject<HTMLDivElement | null>;
  onPointerDown: (event: PointerEvent<HTMLElement>) => void;
  onPointerMove: (event: PointerEvent<HTMLElement>) => void;
  onPointerLeave: () => void;
}

/**
 * Moves the clock with a press or a drag along a film. Near a key frame the line sticks to it, and a press lands exactly
 * there. With ⌥ held nothing sticks.
 */
export const useScrub = (film: RefObject<HTMLElement | null>, [from, to]: Stretch, onDown?: () => void): Scrubs => {
  const { movie, player } = useStudio();
  const ghost = useRef<HTMLDivElement>(null);
  const marks = useMemo(
    () => movie.frames.map(({ key }) => key.film).filter((time) => time >= from && time < to),
    [movie, from, to],
  );
  const at = (event: PointerEvent): Snapped => {
    const box = film.current?.getBoundingClientRect();
    if (!box || box.width === 0) return { time: from, is: false };
    const share = Math.min(1, Math.max(0, (event.clientX - box.left) / box.width));
    const time = from + share * (to - from - 0.002);
    return event.altKey ? { time, is: false } : snap(time, marks, (PULL / box.width) * (to - from));
  };
  const show = ({ time, is }: Snapped): void => {
    const { current: line } = ghost;
    if (!line) return;
    line.style.left = `${((time - from) / (to - from)) * 100}%`;
    line.style.opacity = "1";
    line.toggleAttribute("data-on-key", is);
  };
  return {
    ghost,
    onPointerDown: (event) => {
      if (event.button !== 0 || (event.target instanceof Element && event.target.closest("button"))) return;
      event.currentTarget.setPointerCapture(event.pointerId);
      player.pause();
      onDown?.();
      player.seek(at(event).time);
    },
    onPointerMove: (event) => {
      const now = at(event);
      show(now);
      if (event.currentTarget.hasPointerCapture(event.pointerId)) player.seek(now.time);
    },
    onPointerLeave: () => {
      if (ghost.current) ghost.current.style.opacity = "0";
    },
  };
};
