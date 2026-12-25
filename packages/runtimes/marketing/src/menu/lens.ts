import { isStill } from "../lib/films.ts";
import { type Pulled, pulled, rests } from "./spring.ts";

const SPRING = { pull: 520, drag: 34 } as const;
/** How much larger things are under it. */
const LARGER = 1.07;

/**
 * A piece of glass that lies on the item under the finger. It holds a second copy of the list, which it shifts against its
 * own movement, so that only the part under the lens can be seen, a little larger. A fast lens is drawn out in the direction
 * in which it goes. Gives what moves it to an item, or lets it fade when there is none.
 */
export function createLens(lens: HTMLElement, copy: HTMLElement): (item: HTMLElement | undefined) => void {
  let y: Pulled = { at: 0, speed: 0 };
  let isOn = false;
  let [goal, last, frame] = [0, 0, 0];

  const show = (): void => {
    const drawn = Math.min(0.22, Math.abs(y.speed) / 9000);
    lens.style.transform = `translateY(${y.at.toFixed(2)}px) scale(${(1 - drawn * 0.35).toFixed(4)}, ${(1 + drawn).toFixed(4)})`;
    copy.style.transformOrigin = `18% ${(y.at + lens.offsetHeight / 2).toFixed(2)}px`;
    copy.style.transform = `translateY(${(-y.at).toFixed(2)}px) scale(${LARGER})`;
  };
  const step = (now: number): void => {
    y = pulled(y, goal, SPRING, Math.min(0.05, (now - last) / 1000));
    last = now;
    const isThere = rests(y, goal, 0.1);
    if (isThere) {
      y = { at: goal, speed: 0 };
    }
    show();
    if (!isThere) {
      frame = requestAnimationFrame(step);
    }
  };
  return (item) => {
    lens.toggleAttribute("data-on", item !== undefined);
    if (item === undefined) {
      isOn = false;
      return;
    }
    goal = item.offsetTop;
    lens.style.height = `${item.offsetHeight}px`;
    if (!isOn || isStill()) {
      // It appears where the finger is, and does not come from where it was the last time.
      isOn = true;
      y = { at: goal, speed: 0 };
    }
    cancelAnimationFrame(frame);
    last = performance.now();
    frame = requestAnimationFrame(step);
  };
}
