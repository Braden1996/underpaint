/// <reference lib="dom" />
import { afterEach, beforeEach, describe, expect, test } from "bun:test";

import { Player } from "./player.ts";

const { requestAnimationFrame, cancelAnimationFrame } = globalThis;
let next: FrameRequestCallback | undefined;

/** Draws one picture, this many seconds after the page began. */
const draw = (seconds: number): void => {
  const step = next;
  next = undefined;
  step?.(performance.now() + seconds * 1000);
};

beforeEach(() => {
  globalThis.requestAnimationFrame = (step) => {
    next = step;
    return 1;
  };
  globalThis.cancelAnimationFrame = () => {
    next = undefined;
  };
});
afterEach(() => {
  Object.assign(globalThis, { requestAnimationFrame, cancelAnimationFrame });
});

const begin = (): Player => {
  const player = new Player();
  player.span = () => [0, 10];
  player.load(10);
  player.toggle();
  return player;
};

describe("the clock", () => {
  test("catches up with the sound after a picture that took two seconds", () => {
    const player = begin();
    player.heard = () => 2.1;
    draw(2);
    expect(player.time).toBe(2.1);
  });

  test("does not run through what nobody saw while the page was out of sight", () => {
    const player = begin();
    player.heard = () => 8;
    draw(8);
    expect(player.time).toBeCloseTo(0.1);
  });

  test("stops on the last picture, and begins again at the next press", () => {
    const player = begin();
    player.heard = () => 9;
    player.seek(8);
    draw(1);
    player.heard = () => 10.2;
    draw(2);
    expect([player.time, player.playing]).toEqual([9.999, false]);
    player.toggle();
    expect([player.time, player.playing]).toEqual([0, true]);
  });
});
