import type { Area } from "../film.ts";
import { ease, type Soft, soft } from "./motion.ts";
import type { Format, Pace, Point, Take } from "./take.ts";

/** What a camera sees: the middle and the width of it, in pixels of the picture before any zoom. */
export interface View {
  readonly x: number;
  readonly y: number;
  readonly width: number;
}

/** Where the window lies in a picture that nobody has zoomed into. */
export interface Pane {
  readonly left: number;
  readonly top: number;
  /** Pixels of the picture for one of the page. */
  readonly scale: number;
}

const RATES: Readonly<Record<Pace, number>> = { brisk: 11, calm: 7, slow: 3.4 };
/** The hand never comes nearer to the edge than this share of the picture. */
const EDGE = 0.14;

const clamp = (value: number, low: number, high: number): number => Math.min(high, Math.max(low, value));

export function paneOf({ size: [width, height], margin }: Format, [wide, high]: readonly [number, number]): Pane {
  const scale = Math.min((width - 2 * margin) / wide, (height - 2 * margin) / high);
  return { scale, left: (width - wide * scale) / 2, top: (height - high * scale) / 2 };
}

/** The middle of a view that shows nothing beyond these ends, or as much on one side as on the other. */
const within = (middle: number, long: number, low: number, high: number): number =>
  long >= high - low ? (low + high) / 2 : clamp(middle, low + long / 2, high - long / 2);

/** One camera. It goes to what it is told to see, and keeps the hand in the picture. */
export class Camera {
  readonly pane: Pane;
  readonly #format: Format;
  readonly #window: readonly [number, number];
  /** The narrowest view for which the window has enough pixels. */
  readonly #closest: number;
  #x: Soft;
  #y: Soft;
  #width: Soft;
  #wanted: View;
  #rate = RATES.calm;

  constructor(format: Format, { window, density }: Pick<Take, "density" | "window">) {
    const [width, height] = format.size;
    this.#format = format;
    this.#window = window;
    this.pane = paneOf(format, window);
    this.#closest = (width * this.pane.scale) / density;
    this.#wanted = { x: width / 2, y: height / 2, width };
    [this.#x, this.#y, this.#width] = [soft(width / 2), soft(height / 2), soft(width)];
  }

  get #high(): number {
    return this.#format.size[1] / this.#format.size[0];
  }

  /** The view in which something fills its share, and whether the window has the pixels for it. */
  viewOf({ left, top, width, height }: Area, fill: number): { readonly view: View; readonly isSharp: boolean } {
    const { scale } = this.pane;
    const closer = fill * (this.#format.closer ?? 1);
    const needed = Math.max(width * scale, (height * scale) / this.#high) / closer;
    const wide = Math.max(needed, this.#closest);
    const middle: Point = [left + width / 2, top + height / 2];
    return { view: this.#held(middle, wide), isSharp: needed >= this.#closest * 0.99 };
  }

  /** A view with this place of the window in its middle, unless too much would lie beyond the window. */
  #held([x, y]: Point, width: number): View {
    const { left, top, scale } = this.pane;
    const { margin } = this.#format;
    const [wide, high] = this.#window;
    return {
      x: within(left + x * scale, width, left - margin, left + wide * scale + margin),
      y: within(top + y * scale, width * this.#high, top - margin, top + high * scale + margin),
      width,
    };
  }

  /** Goes there from now on. */
  aim(view: View | undefined, pace: Pace): void {
    const [width, height] = this.#format.size;
    this.#wanted = view ?? { x: width / 2, y: height / 2, width };
    this.#rate = RATES[pace];
  }

  /** Is there at once. */
  stand(view: View | undefined): void {
    this.aim(view, "calm");
    const { x, y, width } = this.#wanted;
    [this.#x, this.#y, this.#width] = [soft(x), soft(y), soft(width)];
  }

  /** Moves on, and says what it sees. With a hand it does not let it out of the picture. */
  step(seconds: number, hand: Point | undefined): View {
    let { x, y } = this.#wanted;
    const { width } = this.#wanted;
    if (hand) {
      const { left, top, scale } = this.pane;
      const [handX, handY] = [left + hand[0] * scale, top + hand[1] * scale];
      const free = 0.5 - EDGE;
      const [across, down] = [width * free, width * this.#high * free];
      x = clamp(x, handX - across, handX + across);
      y = clamp(y, handY - down, handY + down);
      ({ x, y } = this.#held([(x - left) / scale, (y - top) / scale], width));
    }
    this.#x = ease(this.#x, x, this.#rate, seconds);
    this.#y = ease(this.#y, y, this.#rate, seconds);
    this.#width = ease(this.#width, width, this.#rate, seconds);
    return { x: this.#x.follow.value, y: this.#y.follow.value, width: this.#width.follow.value };
  }
}
