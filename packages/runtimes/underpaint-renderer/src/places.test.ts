import { describe, expect, test } from "bun:test";

import { isSame } from "./places.ts";

describe("two places", () => {
  test("are the same when they name the same thing", () => {
    expect(isSame({ kind: "shot", scene: "a.ts", id: "one" }, { kind: "shot", scene: "a.ts", id: "one" })).toBe(true);
  });

  test("are two when a shot of the same name is in another scene", () => {
    expect(isSame({ kind: "shot", scene: "a.ts", id: "one" }, { kind: "shot", scene: "b.ts", id: "one" })).toBe(false);
    expect(isSame({ kind: "person", id: "osric" }, { kind: "prop", id: "osric" })).toBe(false);
  });
});
