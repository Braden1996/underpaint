import { describe, expect, test } from "bun:test";

import { Tapes } from "./tapes.ts";

const begin = (): { tapes: Tapes<string>; asked: string[]; broken: Set<string> } => {
  const asked: string[] = [];
  const broken = new Set<string>();
  const tapes = new Tapes(async (file) => {
    asked.push(file);
    return broken.has(file) ? Promise.reject(new Error("gone")) : Promise.resolve(`sound of ${file}`);
  });
  return { tapes, asked, broken };
};

describe("the sounds of the scenes", () => {
  test("stay while they play, however long ago they were read", async () => {
    const { tapes, asked } = begin();
    await Promise.all(["one", "two", "three", "four", "five", "six"].map(async (file) => tapes.want(file)));
    // Back in the first scene, whose next scene was never heard.
    await tapes.want("one");
    await tapes.want("new");
    expect(tapes.of("one")).toBe("sound of one");
    expect(tapes.of("two")).toBeUndefined();
    expect(asked).toEqual(["one", "two", "three", "four", "five", "six", "new"]);
  });

  test("are asked for again at the next press on play when they did not come", async () => {
    const { tapes, asked, broken } = begin();
    broken.add("one");
    await tapes.want("one");
    await tapes.want("one");
    expect(asked).toEqual(["one"]);
    broken.clear();
    tapes.retry();
    await tapes.want("one");
    expect(tapes.of("one")).toBe("sound of one");
  });
});
