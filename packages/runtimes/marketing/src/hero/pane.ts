import { clamp, mix } from "../lib/share.ts";
import type { Layout } from "./frame.ts";

/** How long the pane stays where somebody put it, in milliseconds. */
const RESTS = 6000;
const STEPS: Readonly<Record<string, readonly [number, number]>> = {
  ArrowLeft: [-60, 0],
  ArrowRight: [60, 0],
  ArrowUp: [0, -40],
  ArrowDown: [0, 40],
};

/** Where the pane is. It floats round Red, and goes where a pointer or the arrow keys take it. */
export class Drag {
  #at: [number, number] | undefined;
  #want: [number, number] = [0, 0];
  #grip: readonly [number, number] | undefined;
  #until = 0;
  #layout: Layout | undefined;

  constructor(button: HTMLElement, onUse: () => void) {
    button.addEventListener("pointerdown", (event) => {
      const [x, y] = this.#at ?? [0, 0];
      this.#grip = [event.clientX - x, event.clientY - y];
      button.setPointerCapture(event.pointerId);
      onUse();
    });
    button.addEventListener("pointermove", ({ clientX, clientY }) => {
      if (this.#grip !== undefined) {
        this.#go(clientX - this.#grip[0], clientY - this.#grip[1]);
      }
    });
    for (const event of ["pointerup", "pointercancel"]) {
      button.addEventListener(event, () => {
        this.#grip = undefined;
      });
    }
    button.addEventListener("keydown", (event) => {
      const step = STEPS[event.key];
      if (step !== undefined) {
        event.preventDefault();
        this.#go(this.#want[0] + step[0], this.#want[1] + step[1]);
        onUse();
      }
    });
  }

  #go(x: number, y: number): void {
    if (this.#layout !== undefined) {
      const { width, height, frame } = this.#layout;
      this.#want = [clamp(x, 0, width), clamp(y, frame[1] + 20, height)];
      this.#until = performance.now() + RESTS;
    }
  }

  /** Where it is now, `passed` seconds after the last call. `drift` is 0 for somebody who wants less movement. */
  move(layout: Layout, now: number, passed: number, drift: number): readonly [number, number] {
    this.#layout = layout;
    const [left, top, wide, high] = layout.frame;
    const isHeld = this.#grip !== undefined;
    const isTaken = isHeld || now < this.#until;
    if (!isTaken) {
      this.#want = [
        left + wide * (0.645 + drift * 0.028 * Math.sin(now * 0.000_55)),
        Math.max(layout.rest, top + high * (0.47 + drift * 0.02 * Math.sin(now * 0.000_83))),
      ];
    }
    const [x, y] = this.#at ?? this.#want;
    const share = isHeld ? 0.35 : Math.min(1, passed * (isTaken ? 9 : 2.4));
    this.#at = [mix(x, this.#want[0], share), mix(y, this.#want[1], share)];
    return this.#at;
  }
}
