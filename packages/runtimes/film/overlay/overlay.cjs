// Puts the code panel on frames of the film. overlay.cjs <jobs.json>, where every job is
// { film, out, panel, t, bad, fix, x, y }: a frame, where the new one goes, and what the panel shows `t` seconds after it came.
const fs = require("node:fs");
const { pathToFileURL } = require("node:url");
const { chromium } = require("playwright");

const [WIDE, TALL] = [1060, 286];
const soft = (u) => { const k = Math.min(1, Math.max(0, u)); return k * k * (3 - 2 * k); };
const url = (type, bytes) => `data:image/${type};base64,${bytes.toString("base64")}`;

(async () => {
  const browser = await chromium.launch();
  const open = async (file, width, height) => {
    const page = await browser.newPage({ viewport: { width, height } });
    page.on("pageerror", (error) => { throw error; });
    await page.goto(pathToFileURL(`${__dirname}/${file}`).href);
    return page;
  };
  const [ink, glass] = [await open("ink.html", WIDE, TALL), await open("glass.html", 1920, 804)];
  await ink.evaluate(() => Promise.all(["20px Mono", "500 20px Sans", "600 20px Sans"].map((font) => document.fonts.load(font))));
  for (const { film, out, panel, t, bad, fix, x, y } of JSON.parse(fs.readFileSync(process.argv[2], "utf8"))) {
    await ink.evaluate((of) => window.draw(...of), [panel, t, bad, fix]);
    const words = await ink.screenshot({ omitBackground: true });
    const good = soft((t - fix) / 0.5), wrong = soft((t - bad) / 0.4) * (1 - good);
    const picture = await glass.evaluate((job) => window.compose(job), {
      film: url("jpeg", fs.readFileSync(film)), ink: url("png", words), seen: soft(t / 0.35),
      box: [x, y + 14 * (1 - soft(t / 0.5)), WIDE / 2, TALL / 2], tone: [wrong + 0.1 * good, 0.15 * wrong + 0.7 * good, 0.1 * wrong + 0.4 * good],
    });
    fs.writeFileSync(out, Buffer.from(picture.split(",")[1], "base64"));
  }
  await browser.close();
})();
