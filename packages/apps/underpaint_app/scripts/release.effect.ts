/**
 * Makes a release of the Mac app on a Mac, and leaves it on GitHub as a draft. A person reads the draft and publishes it.
 *
 *   sgt run underpaint_app:release -- <version>
 */
import { readdir } from "node:fs/promises";
import path from "node:path";

import { $ } from "bun";

import { BOTH, feed, isVersion } from "./plan.ts";

const NEEDS = [
  "APPLE_SIGNING_IDENTITY",
  "APPLE_ID",
  "APPLE_PASSWORD",
  "APPLE_TEAM_ID",
  "TAURI_SIGNING_PRIVATE_KEY",
  "UNDERPAINT_UPDATER_KEY",
] as const;

const root = path.resolve(import.meta.dir, "../../../..");
const made = path.join(root, ".sergeant/work/cargo", BOTH, "release/bundle");
$.cwd(root);

const [version] = process.argv.slice(2);
if (!isVersion(version)) throw new Error("name the version: sgt run underpaint_app:release -- 0.1.0");
if (process.platform !== "darwin") throw new Error("the Mac app is signed on a Mac");
const missing = NEEDS.filter((name) => (process.env[name] ?? "") === "");
if (missing.length > 0) throw new Error(`not set: ${missing.join(", ")}`);

// What is released is what everybody can read.
await $`git fetch --quiet origin main`;
const [head, main, changed] = await Promise.all([
  $`git rev-parse HEAD`.text(),
  $`git rev-parse origin/main`.text(),
  $`git status --porcelain`.text(),
]);
if (changed !== "" || head !== main) throw new Error("release from a clean copy of the newest main");

await $`sgt doctor`;
await $`sgt check`;
await $`sgt test --sealed`;
await $`cargo deny check`;
await $`sgt build`;
await $`bun run --no-env-file ${path.join(import.meta.dir, "bundle.effect.ts")} --target ${BOTH} --version ${version} --bundles app,dmg`;

const only = async (folder: string, ending: string): Promise<string> => {
  const found = (await readdir(folder)).filter((name) => name.endsWith(ending) && name.includes("Underpaint"));
  const [one] = found;
  // Of an earlier version there may be a file too, and it must not go out by mistake.
  if (one === undefined || found.length > 1)
    throw new Error(`${folder} has ${found.length} files that end in ${ending}`);
  return path.join(folder, one);
};
const app = path.join(made, "macos/Underpaint.app");
const archive = await only(path.join(made, "macos"), ".app.tar.gz");
const image = await only(path.join(made, "dmg"), `${version}_universal.dmg`);

await $`codesign --verify --deep --strict ${app}`;
await $`spctl --assess --type execute -v ${app}`;
await $`xcrun stapler validate ${app}`;
await Promise.all(
  ["underpaint_app", "underpaint"].map(
    (name) => $`lipo ${path.join(app, "Contents/MacOS", name)} -verify_arch arm64 x86_64`,
  ),
);

const latest = path.join(made, "latest.json");
const signature = await Bun.file(`${archive}.sig`).text();
const news = feed(version, new Date().toISOString(), path.basename(archive), signature);
await Bun.write(latest, JSON.stringify(news, undefined, 2));
const files = [image, archive, latest];
const tag = `v${version}`;
// The command is released under the same tag, and may be there first.
const there = await $`gh release view ${tag}`.quiet().nothrow();
if (there.exitCode === 0) await $`gh release upload ${tag} ${files}`;
else await $`gh release create ${tag} --draft --generate-notes --target ${head.trim()} ${files}`;
