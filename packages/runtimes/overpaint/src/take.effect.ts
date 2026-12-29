import { mkdir } from "node:fs/promises";
import { join } from "node:path";

import { COLOUR, ended, MARKS } from "@underpaint/film-files";
import { type Format, type Picture, shoot, type Take, type TakeFinding } from "@underpaint/overpaint/take";
import type { Browser } from "playwright-core";

import { launch } from "./browser.effect.ts";
import { encoder } from "./film.effect.ts";
import { openPage, type Used } from "./page.effect.ts";
import { serve, takePage } from "./serve.effect.ts";

/** Pictures in a second of a draft. */
const DRAFT_RATE = 12;

type Draw = (index: number, picture: Picture) => Promise<Uint8Array>;

/** Opens the page of a take, and plays it. A page that throws an error ends the take. */
async function playing<Result>(
  take: Take,
  density: number,
  work: (used: Used, browser: Browser) => Promise<Result>,
): Promise<Result> {
  const browser = await launch();
  const { promise: broken, reject } = Promise.withResolvers<never>();
  try {
    const play = async (): Promise<Result> => {
      const used = await openPage(browser, { ...take, density }, reject);
      const result = await work(used, browser);
      await used.stop();
      return result;
    };
    return await Promise.race([play(), broken]);
  } finally {
    await browser.close();
  }
}

/** Plays a take without taking a picture, and gives what is wrong with it, and how long it is. */
export async function rehearse(
  asked: Take,
): Promise<{ readonly found: readonly TakeFinding[]; readonly seconds: number }> {
  const take = { ...asked, rate: DRAFT_RATE };
  const found: TakeFinding[] = [];
  let pictures = 0;
  const tell = (finding: TakeFinding): void => {
    found.push(finding);
  };
  try {
    await playing(take, 1, async (used) => {
      for await (const picture of shoot(take, { find: used.find, tell })) {
        await used.go(picture, 1000 / take.rate);
        pictures += 1;
      }
    });
  } catch (error) {
    const message = error instanceof Error ? (error.message.split("\n")[0] ?? "") : String(error);
    const fix = "open the page in a browser, do the same, and mend what the console says";
    found.push({ at: pictures / take.rate, who: "the page", rule: "broken-page", severity: "error", message, fix });
  }
  return { found, seconds: pictures / take.rate };
}

/** Takes the raw pictures of one format, and makes a film and its first picture of them. */
class Reel {
  readonly bytes: number;
  readonly #film: Bun.Subprocess<"pipe", "ignore", "inherit">;
  readonly #poster: Bun.Subprocess<"pipe", "ignore", "inherit">;
  #isFirst = true;

  constructor({ name, size: [width, height] }: Format, rate: number, folder: string) {
    this.bytes = width * height * 4;
    const raw = { width, height, rate: String(rate) };
    const video = ["-c:v", "libx264", "-profile:v", "high", "-crf", "20", "-preset", "slow", "-tune", "animation"];
    const file = join(folder, name);
    this.#film = encoder(raw, ["-vf", COLOUR, ...MARKS, ...video, "-movflags", "+faststart", `${file}.mp4`]);
    this.#poster = encoder(raw, ["-frames:v", "1", "-quality", "90", `${file}.webp`]);
  }

  async add(pixels: Uint8Array): Promise<void> {
    if (this.#isFirst) {
      this.#isFirst = false;
      await this.#poster.stdin.write(pixels);
      await this.#poster.stdin.end();
    }
    await this.#film.stdin.write(pixels);
    await this.#film.stdin.flush();
  }

  async end(): Promise<void> {
    await this.#film.stdin.end();
    await Promise.all([ended("ffmpeg", this.#film), ended("ffmpeg", this.#poster)]);
  }

  /** Ends the programs of a take that broke off. */
  kill(): void {
    this.#film.kill();
    this.#poster.kill();
  }
}

/** Opens the page that lays the window, the cursor and the backdrop together. */
async function projector(browser: Browser, take: Take, used: Used): Promise<Draw> {
  const host = await serve(takePage());
  const page = await browser.newPage();
  await page.goto(host.address);
  await page.waitForFunction(() => globalThis.overpaintScreen !== undefined);
  await page.evaluate((what) => globalThis.overpaintScreen?.open(what), take);
  return async (index, picture) => {
    const { png, shape } = await used.see();
    const done = host.exchange(index, png);
    await page.evaluate(async ([at, what, how]) => globalThis.overpaintScreen?.draw(at, what, how), [
      index,
      picture,
      shape,
    ] as const);
    return done;
  };
}

/** A take that asks for something that is not there is not worth its film. */
function refuse({ severity, who, message }: TakeFinding): void {
  if (severity === "error") {
    throw new Error(`${who}: ${message}`);
  }
}

/** Films a take: one film and one first picture for each of its formats. */
export async function record(asked: Take, folder: string, isDraft: boolean): Promise<number> {
  // A draft moves in the same way, and takes a tenth of the time.
  const take = isDraft ? { ...asked, rate: DRAFT_RATE } : asked;
  await mkdir(folder, { recursive: true });
  const reels = take.formats.map((format) => new Reel(format, take.rate, folder));
  try {
    return await playing(take, isDraft ? 1 : take.density, async (used, browser) => {
      const draw = await projector(browser, take, used);
      let index = 0;
      for await (const picture of shoot(take, { find: used.find, tell: refuse })) {
        await used.go(picture, 1000 / take.rate);
        const drawn = await draw(index, picture);
        let from = 0;
        const parts = reels.map(async (reel) => {
          const part = drawn.subarray(from, from + reel.bytes);
          from += reel.bytes;
          return reel.add(part);
        });
        await Promise.all(parts);
        index += 1;
      }
      await Promise.all(reels.map(async (reel) => reel.end()));
      return index / take.rate;
    });
  } finally {
    for (const reel of reels) {
      reel.kill();
    }
  }
}
