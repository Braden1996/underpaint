import { clamp, smooth } from "../lib/share.ts";
import { type Body, type Form, reach, type Room, step } from "./bodies.ts";
import { type Layout, NARROW } from "./frame.ts";
import type { Piece } from "./glass.ts";

/** The pieces, the largest first. */
const FORMS: readonly Form[] = [
  { size: 1, half: [0.92, 1], corner: 0.3, points: 0, out: 0 },
  { size: 0.5, half: [1, 1], corner: 1, points: 3, out: 0.13 },
  { size: 0.6, half: [1, 0.42], corner: 0.42, points: 0, out: 0 },
  { size: 0.42, half: [1, 1], corner: 1, points: 5, out: 0.09 },
];
/** How many of them a narrow screen gets, so that the stage behind them stays in sight. */
const FEW = 2;
/** Where each one starts, as a share of the room. The first starts at its home. */
const STARTS: readonly (readonly [number, number])[] = [
  [0, 0],
  [0.14, 0.62],
  [0.86, 0.7],
  [0.3, 0.2],
];
/** Movement is worked out in steps of this many seconds, so that a slow computer sees the same bounces. */
const TICK = 1 / 120;

/** How far the page has gone into the first piece, and how large the pieces are. */
export interface Dive {
  readonly grown: number;
  readonly size: number;
}

interface Held {
  readonly body: Body;
  readonly grip: readonly [number, number];
  want: [number, number];
}

/** The pieces of glass: they float, bounce off each other, and go where somebody drags or throws them. */
export class Pool {
  #bodies: readonly Body[] = [];
  #room: Room = [0, 0, 1, 1];
  #home: readonly [number, number] = [0, 0];
  #held: Held | undefined;
  #left = 0;
  #pointed: Body | undefined;
  /** How much each piece swells because somebody points at it. */
  readonly #hot: number[] = [];

  /** `sheet` is what somebody touches. `onUse` is called when a piece has to be drawn again. */
  constructor(sheet: HTMLElement, onUse: () => void) {
    const placeOf = ({ clientX, clientY }: PointerEvent): readonly [number, number] => {
      const { left, top } = sheet.getBoundingClientRect();
      return [clientX - left, clientY - top];
    };
    sheet.addEventListener("pointerdown", (event) => {
      const [x, y] = placeOf(event);
      const body = this.#at(x, y);
      if (body !== undefined && event.button === 0) {
        this.#held = { body, grip: [x - body.x, y - body.y], want: [body.x, body.y] };
        body.isHeld = true;
        sheet.setPointerCapture(event.pointerId);
        sheet.dataset["cursor"] = "held";
        onUse();
      }
    });
    sheet.addEventListener("pointermove", (event) => {
      const [x, y] = placeOf(event);
      if (this.#held !== undefined) {
        this.#held.want = [x - this.#held.grip[0], y - this.#held.grip[1]];
        onUse();
      } else if (event.pointerType === "mouse") {
        this.#pointed = this.#at(x, y);
        sheet.dataset["cursor"] = this.#pointed === undefined ? "" : "over";
      }
    });
    for (const end of ["pointerup", "pointercancel", "pointerleave"] as const) {
      sheet.addEventListener(end, () => {
        if (this.#held !== undefined) {
          this.#held.body.isHeld = false;
          this.#held = undefined;
        }
        this.#pointed = undefined;
        sheet.dataset["cursor"] = "";
      });
    }
  }

  #at(x: number, y: number): Body | undefined {
    return this.#bodies.find((body) => {
      const [across, down] = [x - body.x, y - body.y];
      return Math.hypot(across, down) < reach(body, Math.atan2(down, across));
    });
  }

  /** The first piece likes to be here, over what happens in the film. */
  follow(x: number, y: number): void {
    this.#home = [x, y];
  }

  /** Makes room for the pieces. They keep their places when the window changes its size. */
  resize({ width, height, glass, room }: Layout, home: readonly [number, number]): void {
    const old = this.#room;
    this.#room = room;
    this.#home = home;
    const count = width < NARROW ? FEW : FORMS.length;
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

  /** The pieces for the glass. While the page goes into the first one, it grows over the whole screen and the others pass by. */
  show({ grown, size }: Dive, { width, height }: Layout): readonly Piece[] {
    const [first] = this.#bodies;
    const [middle, level] = [first?.x ?? 0, first?.y ?? 0];
    return this.#bodies.map((body, index) => {
      const { form, turn, squash, shake } = body;
      const isChosen = index === 0;
      const past = isChosen ? 1 : 1 + 2.4 * grown;
      const [x, y] = [middle + (body.x - middle) * past, level + (body.y - level) * past];
      const isHot = body === this.#pointed || body.isHeld;
      this.#hot[index] = (this.#hot[index] ?? 0) * 0.86 + (isHot ? 0.14 : 0);
      // The others are gone well before the next part of the page comes.
      const stays = isChosen ? 1 : 1 - smooth(clamp((grown - 0.15) / 0.45));
      const now = body.size * size * (1 + 0.07 * (this.#hot[index] ?? 0)) * (isChosen ? 1 : (1 + 0.9 * grown) * stays);
      const share = isChosen ? grown : 0;
      const between = (from: number, to: number): number => from + (to - from) * share;
      return {
        x: between(x, width / 2),
        y: between(y, height / 2),
        size: now,
        turn: between(turn, 0),
        half: [between(form.half[0] * now, width / 2 + 60), between(form.half[1] * now, height / 2 + 60)],
        corner: between(form.corner * now, 0),
        points: form.points,
        out: form.out,
        squash: [between(squash[0], 0), between(squash[1], 0)],
        shake,
      };
    });
  }
}
