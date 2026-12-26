import { describe, expect, test } from "bun:test";

import { type Block, blockOf, pushed, veilsOf } from "./melt.ts";

const block: Block = {
  share: 1,
  front: 1,
  soft: 1,
  middle: [5, 0, 1],
  size: [1, 1, 2],
  ways: [
    [1, 0, 0],
    [0, 1, 0],
    [0, 0, 1],
  ],
};

describe("a body that melts into a block", () => {
  test("ends on the faces of the block, wherever it was", () => {
    const [x, y, z] = pushed([0.1, 0, 0.9], [0, 0, 0.9], block);
    expect([x, y, z].map((one) => Math.round(one * 1000) / 1000)).toEqual([5.5, 0, 1]);
    const [, , top] = pushed([0, 0, 1.8], [0, 0, 0.9], block);
    expect(top).toBeCloseTo(2);
  });

  test("goes there evenly, and stays as it is without a share", () => {
    const [x] = pushed([0.1, 0, 0.9], [0, 0, 0.9], { ...block, share: 0.5 });
    expect(x).toBeCloseTo(2.8);
    expect(blockOf([0, 1])).toBeUndefined();
    expect(blockOf([])).toBeUndefined();
  });

  test("keeps the head above a soft body", () => {
    const head = blockOf([1, 1, 1, 5, 0, 1, 1, 1, 2, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 1.5, 0, 0, 1]);
    expect(head?.head).toEqual({ neck: [0, 0, 1.5], up: [0, 0, 1] });
    if (!head) return;
    expect(pushed([0.1, 0, 1.7], [0, 0, 0.9], head)).toEqual([0.1, 0, 1.7]);
    expect(pushed([0.1, 0, 1.2], [0, 0, 0.9], head)[0]).toBeGreaterThan(4);
  });

  test("lies down where the ground is a wall", () => {
    const lying: Block = {
      ...block,
      ways: [
        [0, 0, -1],
        [0, 1, 0],
        [1, 0, 0],
      ],
    };
    const [x, , z] = pushed([0.3, 0, 1], [0, 0, 1], lying);
    expect(x).toBeCloseTo(6);
    expect(z).toBeCloseTo(1);
  });
});

describe("what is out of focus", () => {
  test("somebody in a group fades with it, and a slide alone fades by itself", () => {
    const veils = veilsOf(
      [
        { of: new Set(["mara", "cart"]), share: 0.5 },
        { of: new Set(["door"]), share: 0 },
        { of: new Set(), share: 1 },
      ],
      new Map([
        ["mara", 0.5],
        ["tom", 1],
      ]),
    );
    expect(veils.map(({ of }) => [...of])).toEqual([["mara", "cart"], ["tom"]]);
    expect(veils.map(({ edge }) => edge)).toEqual([0.08, 0.09]);
  });
});
