import { parseArgs } from "node:util";

import { check, type Overlay } from "@underpaint/overpaint";
import { chromium } from "playwright-core";

import { type Draw, filmOf, writeFilm, writeStill } from "./film.effect.ts";
import { read, told } from "./overlay.effect.ts";
import { serve } from "./serve.effect.ts";

const HELP = `overpaint check <overlay.ts> [--json]                      find what is wrong with an overlay, and how to fix it
overpaint still <overlay.ts> <film> <second> <out.png>     draw one picture
overpaint render <overlay.ts> <film> <out.mp4>             draw the whole film, with its sound

--from <second>    the second of the overlay at which the film starts. It is 0 without it.`;

/** Opens the overlay in a browser that nobody sees, and gives a function that draws one picture. */
async function drawing<Result>(file: string, work: (draw: Draw) => Promise<Result>): Promise<Result> {
  const host = await serve(file);
  const browser = await chromium.launch({
    // A page that nobody sees still needs WebGL, on a computer without a graphics card too.
    args: ["--enable-unsafe-swiftshader"],
    ...(process.env["OVERPAINT_CHROME"] === undefined
      ? { channel: "chrome" }
      : { executablePath: process.env["OVERPAINT_CHROME"] }),
  });
  try {
    const page = await browser.newPage();
    const { promise: broken, reject } = Promise.withResolvers<never>();
    page.on("pageerror", reject);
    await page.goto(host.address);
    const ready = page.waitForFunction(() => globalThis.overpaint !== undefined, undefined, { timeout: 60_000 });
    await Promise.race([ready, broken]);
    const draw: Draw = async (picture, pixels, time) => {
      const done = host.exchange(picture, pixels);
      const drawn = page.evaluate(([at, second]) => globalThis.overpaint?.draw(at, second), [picture, time] as const);
      await Promise.race([drawn, broken]);
      return done;
    };
    return await work(draw);
  } finally {
    await browser.close();
    await host.stop();
  }
}

/** Prints what is wrong with an overlay. The answer is whether it can be drawn. */
function passes(overlay: Overlay, json: boolean): boolean {
  const found = check(overlay);
  console.log(json ? JSON.stringify(found, null, 2) : told(found));
  return found.every(({ severity }) => severity !== "error");
}

async function run(): Promise<number> {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: { from: { type: "string", default: "0" }, json: { type: "boolean", default: false } },
  });
  const [verb, file, input, ...rest] = positionals;
  const from = Number(values.from);
  if (verb === "check" && file !== undefined) {
    return passes(await read(file), values.json) ? 0 : 1;
  }
  const [last, output = last] = rest;
  const known = (verb === "still" && rest.length === 2) || (verb === "render" && rest.length === 1);
  if (!known || file === undefined || input === undefined || output === undefined) {
    console.error(HELP);
    return 2;
  }
  const overlay = await read(file);
  const film = await filmOf(input, overlay.film.size);
  if (verb === "still") {
    // A picture of something wrong helps to mend it.
    await drawing(file, (draw) => writeStill(film, { from, second: Number(last), output }, draw));
    return 0;
  }
  if (!passes(overlay, values.json)) {
    return 1;
  }
  await drawing(file, (draw) => writeFilm(film, { from, output }, draw));
  return 0;
}

// A film that broke off leaves programs that wait for each other, so this does not wait for them.
try {
  process.exit(await run());
} catch (error) {
  console.error(error instanceof Error ? error.message : error);
  process.exit(1);
}
