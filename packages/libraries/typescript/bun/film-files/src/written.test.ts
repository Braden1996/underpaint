import { expect, test } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { written } from "./written.effect.ts";

test("a film can await a local module before exporting its plan", async () => {
  const folder = mkdtempSync(join(tmpdir(), "film plan-"));
  try {
    const file = join(folder, "cut #1.ts");
    writeFileSync(join(folder, "length.ts"), "export const seconds: number = 3;");
    writeFileSync(file, 'import { seconds } from "./length.ts"; await Bun.sleep(1); export default { seconds };');
    expect(await written(file)).toEqual({ seconds: 3 });
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});
