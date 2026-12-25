import { isStill } from "./films.ts";

/** How near the top of a part must be to the top of the screen for the page to go there, as a share of the screen. */
const NEAR = 0.13;
/** Nobody sees a page move by less than this, in pixels. */
const LEAST = 3;
/** How long nothing may move before the page does, in milliseconds. */
const RESTS = 110;

/** How long the way takes, in milliseconds: a short one is not slower than a long one by much. */
const takes = (far: number): number => 380 + Math.abs(far) * 2.2;

/** From 0 to 1 without a jolt at either end. */
const ease = (share: number): number => share * share * share * (share * (share * 6 - 15) + 10);

/**
 * When somebody has stopped scrolling and the top of a part is nearly at the top of the screen, the page drifts the rest of
 * the way. It never takes the page from somebody who still moves it, and never pulls them back from the middle of a part.
 */
export function startSettling(): void {
  if (isStill()) {
    return;
  }
  const parts = [...document.querySelectorAll<HTMLElement>("main > .band")];
  let waits = 0;
  let frame = 0;
  let isHeld = false;

  const stop = (): void => {
    clearTimeout(waits);
    cancelAnimationFrame(frame);
    frame = 0;
  };
  const settle = (): void => {
    const tops = parts.map((part) => part.getBoundingClientRect().top);
    const [far = Infinity] = tops.toSorted((a, b) => Math.abs(a) - Math.abs(b));
    if (isHeld || Math.abs(far) < LEAST || Math.abs(far) > innerHeight * NEAR) {
      return;
    }
    const from = scrollY;
    const start = performance.now();
    const step = (now: number): void => {
      const share = Math.min(1, Math.max(0, (now - start) / takes(far)));
      scrollTo({ top: from + far * ease(share), behavior: "instant" });
      frame = share < 1 ? requestAnimationFrame(step) : 0;
    };
    frame = requestAnimationFrame(step);
  };
  const plan = (): void => {
    if (frame === 0) {
      clearTimeout(waits);
      waits = window.setTimeout(settle, RESTS);
    }
  };
  addEventListener("scroll", plan, { passive: true });
  addEventListener("wheel", stop, { passive: true });
  addEventListener("keydown", stop);
  addEventListener("pointerdown", stop);
  addEventListener(
    "touchstart",
    () => {
      isHeld = true;
      stop();
    },
    { passive: true },
  );
  const leave = ({ touches }: TouchEvent): void => {
    isHeld = touches.length > 0;
    plan();
  };
  addEventListener("touchend", leave, { passive: true });
  addEventListener("touchcancel", leave, { passive: true });
}
