import { describe, expect, test } from "bun:test";

import { about, type Found } from "./about.ts";
import type { Triple } from "./scene.ts";

const eye: Triple = [0, 0, 2];
const found = (id: string, at: Triple, weight: number): Found => ({ id, at, tall: 1.7, weight });
const shown: ReadonlySet<string> = new Set();
/** The rock right in front of the camera. */
const middle: { at: Triple; tall: number; weight: number } = { at: [0, 3, 1.5], tall: 0.9, weight: 1 };

describe("what a shot is about", () => {
  test("is everybody when somebody is large in its picture", () => {
    const people = [found("ada", [0, 2, 1], 0.9), found("finn", [1, 9, 1], 0.1)];
    expect(about(people, { eye, of: people[0], shown, middle })).toEqual(people);
  });

  test("is whom the script names while the camera still points at a rock", () => {
    const ada = found("ada", [8, 14, 1], 0);
    const [main, ...others] = about([ada], { eye, of: ada, shown, middle });
    expect(main?.at).toEqual(ada.at);
    expect(others).toEqual([]);
  });

  test("is a pier with the people on it, and no more of the pier than a viewer can take in", () => {
    const on = found("ada", [8, 14, 1], 0.1);
    const far = found("crowd", [80, 90, 1], 0.1);
    const pier: Found = { id: "pier", at: [8, 18, 0.4], tall: 16, weight: 1 };
    const [main, ...others] = about([on, far], { eye, of: pier, shown, middle });
    expect(main).toEqual({ at: pier.at, tall: 4, weight: 0.45 });
    expect(others).toEqual([on]);
  });

  test("is the fight that it falls back to when it begins at the hull of a ship", () => {
    const [ada, finn, crowd] = [
      found("ada", [0, -30, 1], 0),
      found("finn", [2, -32, 1], 0),
      found("crowd", [90, 0, 1], 0),
    ];
    const ship: Found = { id: "ship", at: [0, 10, 4], tall: 76, weight: 1 };
    const points = about([ada, finn, crowd], { eye, of: ship, shown: new Set(["ship", "ada", "finn"]), middle });
    expect(points.map(({ at, weight }) => [at, weight])).toEqual([
      [ada.at, 0.45],
      [finn.at, 0.45],
    ]);
  });

  test("is whatever the camera points at when what the script names is not there", () => {
    const [main] = about([], { eye, of: undefined, shown, middle });
    expect(main?.at).toEqual(middle.at);
  });
});
