/**
 * Breaks the renderer of the real app on purpose, in two ways, and looks that the app itself goes on. `scripts/app.sh` starts
 * this.
 */
import path from "node:path";

import { staged, until } from "./stage.ts";

await staged(async ({ movie, copy, start, shown }) => {
  const [gate, letter, { program, renderer }] = await Promise.all([movie("gate"), movie("letter"), copy()]);
  const script = async (name: string): Promise<Bun.BunFile> => {
    const [found] = await Array.fromAsync(new Bun.Glob(`assets/${name}-*.js`).scan({ cwd: renderer }));
    if (found === undefined) throw new Error(`the renderer has no ${name}`);
    return Bun.file(path.join(renderer, found));
  };
  const [entry, main] = await Promise.all([script("index"), script("main")]);
  const [wholeEntry, wholeMain] = await Promise.all([entry.text(), main.text()]);

  // The page imports a file that throws. It says so itself.
  await main.write('throw new Error("broken on purpose");');
  const { app, said } = start(gate, program);
  await until("the page says that it broke", () => (said().includes("broken on purpose") ? true : undefined));

  // Not even the first script runs. The app notices.
  await entry.write("this is no script");
  start(letter, program);
  await until("the app notices a silent page", () => (said().includes("did not start") ? true : undefined));

  // The app was never in danger: with whole files the next window works.
  await Promise.all([entry.write(wholeEntry), main.write(wholeMain)]);
  const again = await movie("manners");
  start(again, program);
  await shown(again);
  if (app.exitCode !== null) throw new Error("the app ended with its page");
});
console.log("ok: two broken pages, and the app went on");
