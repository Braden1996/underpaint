import { expect, test } from "bun:test";

import { serving } from "./processes.ts";

test("only the commands that serve a movie from one place are found", () => {
  const listed = [
    "    1     0 /sbin/init",
    "  420   400 /out/underpaint open /tmp/a/gate --app /out/renderer --leashed",
    "  421   400 /out/underpaint open /films/mine --app /out/renderer --leashed",
    "  422   400 vi /tmp/a/gate",
    "",
  ].join("\n");
  expect(serving(listed, "/tmp/a/")).toEqual([
    { id: 420, parent: 400, args: "/out/underpaint open /tmp/a/gate --app /out/renderer --leashed" },
  ]);
});
