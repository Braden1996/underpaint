import type { Piece } from "../stage/glass.ts";
import { clamp } from "../lib/share.ts";
import { type Body, type Form, reach, type Room, step } from "./bodies.ts";
import type { Layout } from "./frame.ts";

/** The pieces, the largest first. A narrow screen gets the first three. */
const FORMS: readonly Form[] = [
  { size: 1, half: [0.92, 1], corner: 0.3, points: 0, out: 0 },
  { size: 0.56, half: [1, 1], corner: 1, points: 2, out: 0.06 },
  { size: 0.5, half: [1, 1], corner: 1, points: 3, out: 0.13 },
  { size: 0.62, half: [1, 0.42], corner: 0.42, points: 0, out: 0 },
  { size: 0.42, half: [1, 1], corner: 1, points: 5, out: 0.09 },
];
/** Where each one starts, as a share of the room. The first starts at its home. */
const STARTS: readonly (readonly [number, number])[] = [
  [0, 0],
  [0.12, 0.5],
  [0.9, 0.6],
  [0.33, 0.75],
  [0.4, 0.2],
];
const STEPS: Readonly<Record<string, readonly [number, number]>> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, -1],
  ArrowDown: [0, 1],
};
/** Movement is worked out in steps of this many seconds, so that a slow computer sees the same bounces. */
const TICK = 1 / 120;

interface Held {
  readonly body: Body;
  readonly grip: readonly [number, number];
  want: [number, number];
}

/** The pieces of glass: they float, bounce off each other, and go where somebody drags or throws them. */
export class Pool {
  readonly #buttons: readonly HTMLButtonElement[];
  #bodies: readonly Body[] = [];
  #room: Room = [0, 0, 1, 1];
  #home: readonly [number, number] = [0, 0];
  #held: Held | undefined;
  #left = 0;

  constructor(buttons: readonly HTMLButtonElement[], onUse: () => void) {
    this.#buttons = buttons;
    for (const [index, button] of buttons.entries()) {
      button.addEventListener("pointerdown", (event) => {
        const body = this.#bodies[index];
        if (body !== undefined) {
          const { clientX: x, clientY: y } = event;
          this.#held = { body, grip: [x - body.x, y - body.y], want: [body.x, body.y] };
          body.isHeld = true;
          button.setPointerCapture(event.pointerId);
          onUse();
        }
      });
      button.addEventListener("pointermove", ({ clientX, clientY }) => {
        if (this.#held !== undefined) {
          const { grip } = this.#held;
          this.#held.want = [clientX - grip[0], clientY - grip[1]];
          onUse();
        }
      });
      for (const end of ["pointerup", "pointercancel"]) {
        button.addEventListener(end, () => {
          if (this.#held !== undefined) {
            this.#held.body.isHeld = false;
            this.#held = undefined;
          }
        });
      }
      button.addEventListener("keydown", (event) => {
        const way = STEPS[event.key];
        const body = this.#bodies[index];
        if (way !== undefined && body !== undefined) {
          event.preventDefault();
          body.across += way[0] * body.size * 2.4;
          body.down += way[1] * body.size * 2.4;
          // Without movement a push would do nothing, so the piece goes there at once.
          body.x += way[0] * 12;
          body.y += way[1] * 12;
          onUse();
        }
      });
    }
  }

  /** Makes room for the pieces. They keep their places when the window changes its size. */
  resize({ width, height, frame: [left, top, wide, high], glass, room }: Layout): void {
    const old = this.#room;
    this.#room = room;
    this.#home = [
      left + wide * 0.645,
      clamp(top + high * (width < 900 ? 0.33 : 0.43), room[1] + glass, room[3] - glass),
    ];
    const count = width < 900 ? 3 : FORMS.length;
    if (this.#bodies.length !== count) {
      this.#bodies = FORMS.slice(0, count).map((form, index) => {
        const [x, y] = STARTS[index] ?? [0.5, 0.5];
        const at = index * 2.4;
        return {
          form,
          size: glass * form.size,
          x: index === 0 ? this.#home[0] : width * x,
          y: index === 0 ? this.#home[1] : room[1] + (height - room[1]) * y,
          across: Math.cos(at) * glass * 0.3,
          down: Math.sin(at) * glass * 0.3,
          turn: index === 0 ? 0 : 0.35 * index,
          spin: index === 0 ? 0 : 0.16 * (index % 2 === 0 ? 1 : -1),
          squash: [0, 0],
          back: [0, 0],
          shake: 0,
          isHeld: false,
        };
      });
      return;
    }
    for (const body of this.#bodies) {
      body.size = glass * body.form.size;
      body.x *= room[2] / Math.max(1, old[2]);
      body.y = room[1] + ((body.y - old[1]) * (room[3] - room[1])) / Math.max(1, old[3] - old[1]);
    }
  }

  /** `passed` seconds later. With `isStill` nothing moves by itself. */
  move(passed: number, isStill: boolean): void {
    this.#left += passed;
    while (this.#left >= TICK) {
      this.#left -= TICK;
      if (this.#held !== undefined) {
        const { body, want } = this.#held;
        const share = isStill ? 1 : 0.16;
        const [x, y] = [(want[0] - body.x) * share, (want[1] - body.y) * share];
        body.x += x;
        body.y += y;
        // It goes on with a part of the speed at which it was dragged.
        body.across += (x / TICK) * 0.12;
        body.down += (y / TICK) * 0.12;
      }
      if (!isStill) {
        step(this.#bodies, this.#room, this.#home, TICK);
      }
    }
  }

  /** The pieces for the glass, and the buttons on top of them. While the first one grows to the whole picture, it leaves its place. */
  show(grown: number, size: number, [left, top, wide, high]: Layout["frame"], isOn: boolean): readonly Piece[] {
    return this.#bodies.map((body, index) => {
      const { form, x, y, turn, squash, shake } = body;
      const now = body.size * size;
      const button = this.#buttons[index];
      if (button !== undefined) {
        const [across, up] = [reach(body, 0), reach(body, Math.PI / 2)];
        button.hidden = grown > 0.15;
        button.toggleAttribute("data-on", isOn);
        button.style.width = `${across * 2}px`;
        button.style.height = `${up * 2}px`;
        button.style.transform = `translate(${x - across}px, ${y - up}px)`;
      }
      const share = index === 0 ? grown : 0;
      const between = (from: number, to: number): number => from + (to - from) * share;
      return {
        x: between(x, left + wide / 2),
        y: between(y, top + high / 2),
        size: now,
        turn: between(turn, 0),
        half: [between(form.half[0] * now, wide / 2 + 2), between(form.half[1] * now, high / 2 + 2)],
        corner: between(form.corner * now, 0),
        points: form.points,
        out: form.out,
        squash: [between(squash[0], 0), between(squash[1], 0)],
        shake,
      };
    });
  }
}
