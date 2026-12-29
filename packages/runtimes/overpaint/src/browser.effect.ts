import { type Browser, chromium } from "playwright-core";

/** Starts a browser that nobody sees. */
export const launch = async (): Promise<Browser> =>
  chromium.launch({
    // A page that nobody sees still needs WebGL, on a computer without a graphics card too.
    args: ["--enable-unsafe-swiftshader"],
    ...(process.env["OVERPAINT_CHROME"] === undefined
      ? { channel: "chrome" }
      : { executablePath: process.env["OVERPAINT_CHROME"] }),
  });
