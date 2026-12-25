/** A place of its own for each test that starts the real app. */
import { cp, mkdir, mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import path from "node:path";

/** Milliseconds that a test waits for something. */
const PATIENCE = 90_000;
const ROOT = path.resolve(import.meta.dir, "../../../..");
const BUILT = ".sergeant/out/underpaint";

/** Asks until there is an answer. */
export const until = async <T>(
  what: string,
  ask: () => T | undefined | Promise<T | undefined>,
  end: number = performance.now() + PATIENCE,
): Promise<T> => {
  const answer = await ask();
  if (answer !== undefined) return answer;
  if (performance.now() > end) throw new Error(`this never came true: ${what}`);
  await Bun.sleep(200);
  return until(what, ask, end);
};

export interface Stage {
  /** Its folder, which is gone after the test. */
  readonly place: string;
  /** Copies an example into a folder of its own. */
  readonly movie: (name: string) => Promise<string>;
  /** Copies the whole app, so that a test can break it. The answer is its program and the folder of its renderer. */
  readonly copy: () => Promise<{ program: string; renderer: string }>;
  /** Starts the app. `said` holds what it writes down. */
  readonly start: (folder: string, program?: string) => { app: Bun.Subprocess; said: () => string };
  /** Waits until windows show these movies: the app then remembers them, with a frame of each. */
  readonly shown: (...folders: string[]) => Promise<void>;
}

/** Gives a test its place, and leaves nothing of it behind. */
export const staged = async (test: (stage: Stage) => Promise<void>): Promise<void> => {
  if (process.platform === "win32") throw new Error("this test knows Linux and macOS");
  const built = path.join(ROOT, BUILT);
  if (!(await Bun.file(path.join(built, "main/underpaint-main")).exists())) throw new Error("run `sgt build` first");
  const place = await realpath(await mkdtemp(path.join(tmpdir(), "underpaint-real-")));
  const home = path.join(place, "home");
  await mkdir(home);
  // What this person opened in their own app stays as it is.
  const env = { ...process.env, HOME: home, XDG_DATA_HOME: home, XDG_CACHE_HOME: home, XDG_CONFIG_HOME: home };
  const open: Bun.Subprocess[] = [];

  const files = (pattern: string): Promise<string[]> =>
    Array.fromAsync(new Bun.Glob(pattern).scan({ cwd: home, absolute: true }));

  const stage: Stage = {
    place,
    movie: async (name) => {
      const folder = path.join(place, name);
      await mkdir(folder, { recursive: true });
      await cp(path.join(ROOT, `examples/${name}.scene.json`), path.join(folder, `${name}.scene.json`));
      return folder;
    },
    copy: async () => {
      const whole = path.join(place, "app");
      const out = path.join(whole, BUILT);
      await Promise.all(
        ["main", "cli", "renderer"].map((part) =>
          cp(path.join(built, part), path.join(out, part), { recursive: true }),
        ),
      );
      await mkdir(path.join(whole, "examples"));
      return { program: path.join(out, "main/underpaint-main"), renderer: path.join(out, "renderer") };
    },
    start: (folder, program = path.join(built, "main/underpaint-main")) => {
      const app = Bun.spawn([program, folder], { env, stdin: "ignore", stdout: "inherit", stderr: "pipe" });
      open.push(app);
      let said = "";
      const listen = async (): Promise<void> => {
        const decoder = new TextDecoder();
        for await (const part of app.stderr) {
          said += decoder.decode(part, { stream: true });
          process.stderr.write(part);
        }
      };
      listen().catch((fault: unknown) => {
        reportError(fault);
      });
      return { app, said: () => said };
    },
    shown: async (...folders) => {
      await until(`windows show ${folders.join(" and ")}`, async () => {
        const [[kept], posters] = await Promise.all([files("**/desk.json"), files("**/posters/*.png")]);
        if (kept === undefined || posters.length < folders.length) return undefined;
        const text = await Bun.file(kept).text();
        return folders.every((folder) => text.includes(JSON.stringify(folder))) ? true : undefined;
      });
    },
  };
  try {
    await test(stage);
  } finally {
    for (const one of open) one.kill("SIGKILL");
    await rm(place, { recursive: true, force: true });
  }
};
