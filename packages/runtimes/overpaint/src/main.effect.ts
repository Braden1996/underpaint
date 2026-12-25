import { parseArgs } from "node:util";

import { check, type Finding, type Overlay } from "@underpaint/overpaint";
import type { Take } from "@underpaint/overpaint/take";

import { launch } from "./browser.effect.ts";
import { type Draw, filmOf, writeFilm, writeStill } from "./film.effect.ts";
import { isTake, read, told } from "./overlay.effect.ts";
import { overlayPage, serve } from "./serve.effect.ts";
import { record, rehearse } from "./take.effect.ts";

const HELP = `overpaint check <file.ts> [--json]                         find what is wrong with an overlay or a take, and how to fix it
overpaint still <overlay.ts> <film> <second> <out.png>     draw one picture
overpaint render <overlay.ts> <film> <out.mp4>             draw the whole film, with its sound
overpaint record <take.ts> <folder>                        film a page that somebody uses

--from <second>    the second of the overlay at which the film starts. It is 0 without it.
--draft            film a take quickly, with fewer pictures and pixels.`;

/** Opens the overlay in a browser that nobody sees, and gives a function that draws one picture. */
async function drawing<Result>(file: string, work: (draw: Draw) => Promise<Result>): Promise<Result> {
  const host = await serve(overlayPage(file));
  const browser = await launch();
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

/** Prints what is wrong. The answer is whether it can be drawn. */
function passes(found: readonly Finding<string>[], json: boolean): boolean {
  console.log(json ? JSON.stringify(found, null, 2) : told(found));
  return found.every(({ severity }) => severity !== "error");
}

/** Plays a take without a camera, and says what is wrong with it. */
async function checkTake(take: Take, json: boolean): Promise<number> {
  const { found, seconds } = await rehearse(take);
  const isGood = passes(found, json);
  if (!json) {
    console.log(`${seconds.toFixed(1)} s`);
  }
  return isGood ? 0 : 1;
}

async function overlaid(
  verb: string,
  file: string,
  overlay: Overlay,
  from: number,
  rest: readonly string[],
): Promise<number> {
  const [input, last, output = last] = rest;
  const known = (verb === "still" && rest.length === 3) || (verb === "render" && rest.length === 2);
  if (!known || input === undefined || output === undefined) {
    console.error(HELP);
    return 2;
  }
  const film = await filmOf(input, overlay.film.size);
  if (verb === "still") {
    // A picture of something wrong helps to mend it.
    await drawing(file, (draw) => writeStill(film, { from, second: Number(last), output }, draw));
    return 0;
  }
  if (!passes(check(overlay), false)) {
    return 1;
  }
  await drawing(file, (draw) => writeFilm(film, { from, output }, draw));
  return 0;
}

async function run(): Promise<number> {
  const { positionals, values } = parseArgs({
    allowPositionals: true,
    options: {
      draft: { type: "boolean", default: false },
      from: { type: "string", default: "0" },
      json: { type: "boolean", default: false },
    },
  });
  const [verb, file, ...rest] = positionals;
  if (verb === undefined || file === undefined) {
    console.error(HELP);
    return 2;
  }
  const what = await read(file);
  if (!isTake(what)) {
    return verb === "check"
      ? passes(check(what), values.json)
        ? 0
        : 1
      : overlaid(verb, file, what, Number(values.from), rest);
  }
  const [folder] = rest;
  if (verb === "record" && folder !== undefined) {
    const seconds = await record(what, folder, values.draft);
    console.log(`${what.formats.map(({ name }) => `${name}.mp4`).join(", ")}: ${seconds.toFixed(1)} s`);
    return 0;
  }
  if (verb === "check") {
    return checkTake(what, values.json);
  }
  console.error(HELP);
  return 2;
}

// A film that broke off leaves programs that wait for each other, so this does not wait for them.
try {
  process.exit(await run());
} catch (error) {
  console.error(error instanceof Error ? error.message : error);
  process.exit(1);
}
