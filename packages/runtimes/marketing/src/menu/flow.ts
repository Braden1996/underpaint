import { isStill } from "../lib/films.ts";
import { clamp } from "../lib/share.ts";
import { createGlass, type MenuGlass } from "./glass.ts";
import { pictureOf } from "./picture.ts";
import { brightAt, dropAt, insetOf } from "./shape.ts";
import { type Pulled, pulled, rests } from "./spring.ts";

/** The elements that the glass flows between. */
export interface Flowing {
  readonly menu: HTMLElement;
  readonly canvas: HTMLCanvasElement;
  /** The bar of glass that it comes out of. */
  readonly bar: HTMLElement;
  readonly sheet: HTMLElement;
  readonly words: HTMLElement;
}

export interface Flow {
  /** Lets the glass pour out of the bar, or flow back. `then` is called when it has come to rest. */
  readonly go: (open: boolean, then: () => void) => void;
  /** Makes the glass before it is needed, because that takes longer than a frame. */
  readonly warm: () => void;
}

/** The sheet falls a little ahead of its width, and both go slightly too far. Back in the bar, nothing swings. */
const OPENS = { high: { pull: 330, drag: 25 }, wide: { pull: 270, drag: 23 } } as const;
const CLOSES = { high: { pull: 420, drag: 40 }, wide: { pull: 480, drag: 42 } } as const;
const SHARP = 2;
/** The part of the way after which the words begin to show. */
const WORDS = 0.25;
const REST: Pulled = { at: 0, speed: 0 };

/** Moves the glass of a menu. Without WebGL, the sheet has a plain ground and grows in the same way. */
export function createFlow({ menu, canvas, bar, sheet, words }: Flowing): Flow {
  let glass: MenuGlass | undefined;
  let isMade = false;
  let [wide, high] = [REST, REST];
  let frame = 0;
  let [goal, last] = [0, 0];
  let done: (() => void) | undefined;
  /** Where the page was when it was copied. */
  let copiedAt = 0;
  let places = { bar: new DOMRect(), sheet: new DOMRect() };

  const make = (): void => {
    if (!isMade) {
      isMade = true;
      glass = createGlass(canvas);
      menu.toggleAttribute("data-plain", glass === undefined);
    }
  };

  /** Copies the page behind the glass, once. It stays the same while the menu is open, because a scroll closes it. */
  const prepare = (): void => {
    make();
    copiedAt = scrollY;
    const box = canvas.getBoundingClientRect();
    const from = (element: Element): DOMRect => {
      const { left, top, width, height } = element.getBoundingClientRect();
      return new DOMRect(left - box.left, top - box.top, width, height);
    };
    places = { bar: from(bar), sheet: from(sheet) };
    const sharp = Math.min(devicePixelRatio, SHARP);
    glass?.over(pictureOf(box, sharp, [bar.parentElement ?? bar]), box.width, box.height, sharp);
  };

  const show = (): void => {
    const drop = dropAt(places.bar, places.sheet, wide.at, high.at);
    sheet.style.clipPath = insetOf(places.sheet, drop);
    // The words keep their distance to the left side of the glass while it gets wider, and come and go with it.
    words.style.transform = `translateX(${Math.max(0, drop.sheet.left - places.sheet.left).toFixed(1)}px)`;
    sheet.style.opacity = clamp((high.at - WORDS) / (1 - 2 * WORDS)).toFixed(3);
    glass?.draw(drop, brightAt(high.at));
  };

  const step = (now: number): void => {
    const seconds = last === 0 ? 1 / 120 : Math.min(0.05, (now - last) / 1000);
    if (last === 0 && goal === 1) {
      prepare();
    }
    last = now;
    const by = goal === 1 ? OPENS : CLOSES;
    high = pulled(high, goal, by.high, seconds);
    wide = pulled(wide, goal, by.wide, seconds);
    const isThere = rests(high, goal) && rests(wide, goal);
    if (isThere) {
      [high, wide] = [
        { at: goal, speed: 0 },
        { at: goal, speed: 0 },
      ];
    }
    show();
    if (isThere) {
      done?.();
    } else {
      frame = requestAnimationFrame(step);
    }
  };

  return {
    warm: make,
    go: (open, then) => {
      cancelAnimationFrame(frame);
      done = then;
      const isAgain = open && high.at > 0 && scrollY === copiedAt;
      goal = open ? 1 : 0;
      last = isAgain || !open ? performance.now() : 0;
      if (isStill()) {
        [high, wide] = [
          { at: goal, speed: 0 },
          { at: goal, speed: 0 },
        ];
      }
      frame = requestAnimationFrame(step);
    },
  };
}
