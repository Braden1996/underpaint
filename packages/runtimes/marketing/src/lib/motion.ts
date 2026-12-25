import { clamp } from "./share.ts";

/** How far the page has gone through a tall section whose content is pinned to the screen, from 0 to 1. */
export function through(section: Element): number {
  const { top, height } = section.getBoundingClientRect();
  return clamp(-top / Math.max(1, height - innerHeight));
}

/** Calls while the section is on the screen, once for each frame in which the page moved. */
export function onScroll(section: Element, call: () => void): void {
  let waits = false;
  const run = (): void => {
    waits = false;
    const { top, bottom } = section.getBoundingClientRect();
    if (top < innerHeight && bottom > 0) {
      call();
    }
  };
  const ask = (): void => {
    if (!waits) {
      waits = true;
      requestAnimationFrame(run);
    }
  };
  addEventListener("scroll", ask, { passive: true });
  addEventListener("resize", ask);
  call();
}
