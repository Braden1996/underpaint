import { join, resolve } from "node:path";

import type { Act, Found, Picture, Take, Target } from "@underpaint/overpaint/take";
import type { Browser, Locator, Page } from "playwright-core";

import { clockScript } from "./serve.effect.ts";

/** The page of a take, which goes from picture to picture and never by itself. */
export interface Used {
  readonly find: (target: Target) => Promise<Found>;
  /** Does what a picture says, and lets the page live as long as the picture lasts. */
  readonly go: (picture: Picture, milliseconds: number) => Promise<void>;
  /** What the page looks like now, and which cursor it wants. */
  readonly see: () => Promise<{ readonly png: Uint8Array; readonly shape: "arrow" | "hand" }>;
  readonly stop: () => Promise<void>;
}

/** Real milliseconds in which a page gets ready before its clock is held: fonts, shaders and pictures. */
const WARMS = 2500;

/** Serves a folder with a built page. */
function host(folder: string): Bun.Server<undefined> {
  const root = resolve(folder);
  return Bun.serve({
    hostname: "127.0.0.1",
    port: 0,
    fetch: async ({ url }) => {
      const { pathname } = new URL(url);
      // `join` takes every `..` out of the path before the folder is put before it.
      const asked = join("/", decodeURIComponent(pathname), pathname.endsWith("/") ? "index.html" : "");
      const file = Bun.file(join(root, asked));
      return (await file.exists()) ? new Response(file) : new Response(null, { status: 404 });
    },
  });
}

const locate = (page: Page, target: Target): Locator =>
  "css" in target ? page.locator(target.css) : page.getByRole(target.role, { name: target.name, exact: true });

/** Looks for a target as somebody would who sits before the page: what is not to be seen is not there. */
async function find(page: Page, target: Target): Promise<Found> {
  const all = locate(page, target).filter({ visible: true });
  const count = await all.count();
  const one = all.nth(target.nth ?? 0);
  const box = count > (target.nth ?? 0) ? await one.boundingBox() : null;
  const size = page.viewportSize();
  if (box === null || size === null) {
    return { count };
  }
  const [across, down] = target.spot ?? [0.5, 0.5];
  const [x, y] = [box.x + box.width * across, box.y + box.height * down];
  if (x < 0 || y < 0 || x > size.width || y > size.height) {
    return { count };
  }
  const area = { left: box.x, top: box.y, width: box.width, height: box.height };
  const under = await one.evaluate(
    (element, [left, top]) => {
      const seen = document.elementFromPoint(left, top);
      if (seen === null || element.contains(seen) || seen.contains(element)) {
        return "";
      }
      const label = seen.textContent.trim().slice(0, 40);
      return seen.getAttribute("aria-label") ?? (label === "" ? seen.tagName.toLowerCase() : label);
    },
    [x, y] as const,
  );
  return under === "" ? { count, area } : { count, area, under: `"${under}"` };
}

async function act(page: Page, what: Act): Promise<void> {
  switch (what.kind) {
    case "down":
      return page.mouse.down();
    case "up":
      return page.mouse.up();
    case "keys":
      return page.keyboard.press(what.keys);
    case "letter":
      return page.keyboard.type(what.letter);
    case "scroll":
      return page.evaluate(
        ([by]) => {
          const over = [...document.querySelectorAll(":hover")].toReversed();
          const box = over.find(
            (element) =>
              element.scrollHeight > element.clientHeight &&
              ["auto", "scroll"].includes(getComputedStyle(element).overflowY),
          );
          box?.scrollBy({ top: by, behavior: "instant" });
        },
        [what.by] as const,
      );
    default:
      throw new Error("Unknown action");
  }
}

/** Opens the page of a take in a browser, waits until it is ready, and holds its clock. */
export async function openPage(browser: Browser, take: Take, broken: (error: Error) => void): Promise<Used> {
  const isAddress = /^https?:/u.test(take.page);
  const server = isAddress ? undefined : host(take.page);
  const [width, height] = take.window;
  const context = await browser.newContext({
    viewport: { width, height },
    deviceScaleFactor: take.density,
    colorScheme: "dark",
  });
  await context.addInitScript({ content: await clockScript() });
  const page = await context.newPage();
  page.on("pageerror", broken);
  await page.goto(server?.url.href ?? take.page);
  await locate(page, take.ready).first().waitFor({ timeout: 60_000 });
  await page.evaluate(async () => document.fonts.ready.then(() => true));
  await page.mouse.move(take.home[0] * width, take.home[1] * height);
  await page.waitForTimeout(WARMS);
  await page.evaluate(() => globalThis.overpaintClock?.hold());
  const session = await context.newCDPSession(page);
  let at: readonly [number, number] = [take.home[0], take.home[1]];
  return {
    find: async (target) => find(page, target),
    go: async ({ moments, acts }, milliseconds) => {
      at = moments.at(0)?.hand ?? at;
      await page.mouse.move(...at);
      await acts.reduce(async (before, what) => {
        await before;
        await act(page, what);
      }, Promise.resolve());
      await page.evaluate(async (long) => globalThis.overpaintClock?.step(long), milliseconds);
    },
    see: async () => {
      const [{ data }, shape] = await Promise.all([
        session.send("Page.captureScreenshot", { format: "png", optimizeForSpeed: true }),
        page.evaluate(([x, y]) => {
          const under = document.elementFromPoint(x, y);
          return under !== null && getComputedStyle(under).cursor === "pointer" ? "hand" : "arrow";
        }, at),
      ]);
      return { png: Uint8Array.fromBase64(data), shape };
    },
    stop: async () => {
      await context.close();
      await server?.stop(true);
    },
  };
}
