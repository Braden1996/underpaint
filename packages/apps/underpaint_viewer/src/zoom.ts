import { type RefObject, useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";

import type { Player, Stretch } from "./player.ts";

const MOST = 12;

export interface Zoom {
  /** How many times as wide as the window the film is. */
  zoom: number;
  /** Shows all of it again. */
  fit: () => void;
}

/** Listens to two fingers on a trackpad, or the wheel with ⌘, and says how many times larger they ask for. */
export const pinched = (box: HTMLElement, onPinch: (by: number, event: WheelEvent) => void): (() => void) => {
  // React listens to the wheel without the right to stop it, and the browser would magnify the page.
  const turn = (event: WheelEvent): void => {
    if (!event.ctrlKey && !event.metaKey) return;
    event.preventDefault();
    onPinch(Math.exp(-event.deltaY * 0.01), event);
  };
  box.addEventListener("wheel", turn, { passive: false });
  return () => {
    box.removeEventListener("wheel", turn);
  };
};

/**
 * A film that grows under two fingers, or under the wheel with ⌘. The second under the pointer stays where it is, and
 * while the film plays the line stays in sight. The first pixels hold names, and do not grow.
 */
export const useZoom = (
  scroll: RefObject<HTMLElement | null>,
  player: Player,
  [from, to]: Stretch,
  names = 0,
): Zoom => {
  const [zoom, magnify] = useState(1);
  const held = useRef<{ x: number; share: number }>(undefined);
  useEffect(() => {
    const box = scroll.current;
    if (!box) return undefined;
    return pinched(box, (by, event) => {
      const x = event.clientX - box.getBoundingClientRect().left;
      held.current = { x, share: (box.scrollLeft + x - names) / (box.scrollWidth - names) };
      magnify((now) => Math.min(MOST, Math.max(1, now * by)));
    });
  }, [scroll, names]);
  useLayoutEffect(() => {
    const [box, hold] = [scroll.current, held.current];
    if (box && hold) box.scrollLeft = names + hold.share * (box.scrollWidth - names) - hold.x;
  }, [scroll, zoom, names]);
  useEffect(() => {
    if (zoom <= 1.01) return undefined;
    return player.watch(() => {
      const box = scroll.current;
      if (!box) return;
      const at = names + ((player.time - from) / (to - from)) * (box.scrollWidth - names);
      const seen = at - box.scrollLeft;
      if (seen < names || seen > box.clientWidth - 24) box.scrollLeft = at - box.clientWidth * 0.3;
    });
  }, [player, scroll, from, to, zoom, names]);
  const fit = useCallback(() => {
    held.current = undefined;
    magnify(1);
  }, []);
  return { zoom, fit };
};
