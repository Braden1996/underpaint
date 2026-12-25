import { parseArgs } from "node:util";

import { chromium } from "playwright-core";

import { filmOf, writeFilm } from "./film.effect.ts";
import { serve } from "./serve.effect.ts";

const { positionals, values } = parseArgs({
  allowPositionals: true,
  options: { from: { type: "string", default: "0" }, still: { type: "string", multiple: true, default: [] } },
});
const [overlay, input, output] = positionals;
if (overlay === undefined || input === undefined || output === undefined) {
  console.error("overpaint <overlay.ts> <film> <out.mp4> [--from <second>] [--still <second>]...");
  process.exit(2);
}

const host = await serve(overlay);
const browser = await chromium.launch({
  // A page that nobody sees still needs WebGL, on a computer without a graphics card too.
  args: ["--enable-unsafe-swiftshader"],
  ...(process.env["OVERPAINT_CHROME"] === undefined
    ? { channel: "chrome" }
    : { executablePath: process.env["OVERPAINT_CHROME"] }),
});
try {
  const page = await browser.newPage({ viewport: { width: 1920, height: 1080 } });
  page.on("pageerror", (error) => {
    console.error(error.message);
  });
  await page.goto(host.address);
  await page.waitForFunction(() => globalThis.overpaint !== undefined, undefined, { timeout: 30_000 });
  const [width, height] = await page.evaluate(
    () => [globalThis.overpaint?.width ?? 0, globalThis.overpaint?.height ?? 0] as const,
  );
  const film = await filmOf(input, width, height);
  const draw = async (picture: number, pixels: Uint8Array, time: number): Promise<Uint8Array> => {
    const done = host.exchange(picture, pixels);
    await page.evaluate(([at, second]) => globalThis.overpaint?.draw(at, second), [picture, time] as const);
    return done;
  };
  await writeFilm(film, { from: Number(values.from), stills: values.still.map(Number), output }, draw);
} finally {
  await browser.close();
  await host.stop();
}
