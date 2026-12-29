/**
 * Packs the app: the shell, the command, the two pages and the examples. `sgt build` makes the pages first.
 *
 *   sgt run underpaint-main:bundle -- [--target <triple>] [--version <version>] [--bundles <kinds>]
 *
 * On a Mac, Tauri signs with APPLE_SIGNING_IDENTITY and has Apple check the app when APPLE_ID, APPLE_PASSWORD and
 * APPLE_TEAM_ID are there. Without them the app runs on the computer that made it.
 */
import { mkdir } from "node:fs/promises";
import path from "node:path";
import { parseArgs } from "node:util";

import { $ } from "bun";

import { BOTH, command, settings, sidecar, triples } from "./plan.ts";

const { values } = parseArgs({
  options: { target: { type: "string" }, version: { type: "string" }, bundles: { type: "string" } },
});
const unit = path.resolve(import.meta.dir, "..");
const root = path.resolve(unit, "../../..");
const work = path.join(root, ".sergeant/work/cargo");
const staged = path.join(root, ".sergeant/work/app");
const env = { ...process.env, CARGO_TARGET_DIR: work };

const host = async (): Promise<string> => {
  const said = await $`rustc --version --verbose`.text();
  const found = /^host: (?<triple>.+)$/mu.exec(said)?.groups?.["triple"];
  if (found === undefined) throw new Error("rustc does not say what this computer is");
  return found;
};

const target = values.target ?? (await host());
const all = triples(target);
await mkdir(staged, { recursive: true });
await $`cargo build --release --locked --package underpaint_cli ${all.flatMap((triple) => ["--target", triple])}`
  .cwd(root)
  .env(env);
await Promise.all(all.map(async (triple) => $`cp ${command(work, triple)} ${sidecar(staged, triple)}`));
if (target === BOTH) {
  await $`lipo -create ${all.map((triple) => sidecar(staged, triple))} -output ${sidecar(staged, BOTH)}`;
}

const config = path.join(staged, "tauri.json");
const wish = { root: "../../..", staged, version: values.version, key: process.env["UNDERPAINT_UPDATER_KEY"] };
await Bun.write(config, JSON.stringify(settings(wish)));
const kinds = values.bundles === undefined ? [] : ["--bundles", values.bundles];
await $`bun x tauri build --ci --target ${target} --config ${config} ${kinds}`.cwd(unit).env(env);
