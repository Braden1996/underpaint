/**
 * Starts the real app and opens two movies in it, the second one while the app runs already. Then the app dies at once, and
 * nothing that it started may stay behind. `scripts/app.sh` starts this.
 */
import { cp, mkdir, mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";

import { $ } from "bun";

import { type Process, serving } from "./processes.ts";

/** Milliseconds after the start of this script when it gives up. */
const PATIENCE = 90_000;
const root = path.resolve(import.meta.dir, "../../../..");
const program = path.join(root, ".sergeant/out/underpaint/main/underpaint-main");
if (process.platform === "win32") throw new Error("this test knows Linux and macOS");
if (!(await Bun.file(program).exists())) throw new Error("run `sgt build` first");

const place = await realpath(await mkdtemp(path.join(tmpdir(), "underpaint-real-")));
const home = path.join(place, "home");
// What this person opened in their own app stays as it is.
const env = { ...process.env, HOME: home, XDG_DATA_HOME: home, XDG_CACHE_HOME: home, XDG_CONFIG_HOME: home };

const movie = async (name: string): Promise<string> => {
  const folder = path.join(place, name);
  await mkdir(folder, { recursive: true });
  await cp(path.join(root, `examples/${name}.scene.json`), path.join(folder, `${name}.scene.json`));
  return folder;
};

/** Asks until there is an answer. */
const until = async <T>(
  what: string,
  ask: () => T | undefined | Promise<T | undefined>,
  end = PATIENCE,
): Promise<T> => {
  const answer = await ask();
  if (answer !== undefined) return answer;
  if (performance.now() > end) throw new Error(`this never came true: ${what}`);
  await Bun.sleep(200);
  return until(what, ask, end);
};

const commands = async (): Promise<Process[]> => serving(await $`ps -A -ww -o pid=,ppid=,args=`.text(), place);

const files = (pattern: string): Promise<string[]> =>
  Array.fromAsync(new Bun.Glob(pattern).scan({ cwd: home, absolute: true }));

/** The app remembers a movie when its window has loaded the desk, and keeps a frame of each one. */
const shown = async (...folders: string[]): Promise<void> => {
  await until(`windows show ${folders.join(" and ")}`, async () => {
    const [[kept], posters] = await Promise.all([files("**/desk.json"), files("**/posters/*.png")]);
    if (kept === undefined || posters.length < folders.length) return undefined;
    const text = await Bun.file(kept).text();
    return folders.every((folder) => text.includes(JSON.stringify(folder))) ? true : undefined;
  });
};

const start = (folder: string): Bun.Subprocess =>
  Bun.spawn([program, folder], { env, stdin: "ignore", stdout: "inherit", stderr: "inherit" });

const open: Bun.Subprocess[] = [];
try {
  await mkdir(home);
  const [gate, letter] = await Promise.all([movie("gate"), movie("letter")]);
  const app = start(gate);
  open.push(app);
  await shown(gate);

  // Whoever starts the app again gets another window of the first one.
  const again = start(letter);
  open.push(again);
  await shown(gate, letter);
  await until("the second start ends by itself", () => again.exitCode ?? undefined);
  const both = await commands();
  if (both.length !== 2 || both.some((command) => command.parent !== app.pid)) {
    throw new Error(`not two commands of one app: ${JSON.stringify(both)}`);
  }

  app.kill("SIGKILL");
  await until("the commands end with the app", async () => ((await commands()).length === 0 ? true : undefined));
} finally {
  for (const one of open) one.kill("SIGKILL");
  await rm(place, { recursive: true, force: true });
}
console.log("ok: two movies opened in one app, and nothing stayed behind when it died");
