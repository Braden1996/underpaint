#!/usr/bin/env bash
# Checks every good example, and a first scene as somebody who starts with Underpaint gets it: it has no faults, and its types agree.
set -euo pipefail

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-.sergeant/work/cargo}"
cargo build --package underpaint_cli --locked
underpaint="$CARGO_TARGET_DIR/debug/underpaint"

for scene in gate.scene.json letter.scene.json manners.scene.json rescue.ts last-train.ts the-rider.ts the-part.ts under-the-door.ts the-turn.ts gate/gate.ts the-key western/standoff.ts western/crossing.ts western/ambush.ts film-language; do
  echo "examples/$scene"
  "$underpaint" check "examples/$scene"
done

first="$(mktemp -d)"
trap 'rm -rf "$first"' EXIT
"$underpaint" init "$first/film"
"$underpaint" check "$first/film/scene.ts"
# Exercise the same local compiler discovery as a project on Windows or macOS.
printf '%s\n' '{"private":true,"devDependencies":{"typescript":"7.1.2"}}' > "$first/package.json"
(cd "$first" && bun install --ignore-scripts)
compiler="$first/node_modules/typescript/bin/tsc"
node "$compiler" --project "$first/film"
node "$compiler" --ignoreConfig --noEmit --target esnext --module nodenext --allowImportingTsExtensions --strict --skipLibCheck examples/rescue.ts examples/film-language/*.ts
unset UNDERPAINT_TSC
"$underpaint" suggest "$first/film/scene.ts" --types required --json > "$first/pass.json"
cp packages/libraries/rust/pure/block-in-script/fixtures/rejected.ts.txt "$first/film/rejected.ts"
status=0
"$underpaint" suggest "$first/film/rejected.ts" --types required --json > "$first/fail.json" || status=$?
test "$status" = 1
# Also test an explicit executable, including the .exe path on Windows.
native="$(cd "$first" && node --input-type=module -e '
  import fs from "node:fs";
  import module from "node:module";
  import path from "node:path";
  import url from "node:url";
  import getExePath from "./node_modules/typescript/lib/getExePath.js";
  console.log(getExePath({ fs, module, path, url }));
')"
for scene in held shared insert fragment stride haul; do
  UNDERPAINT_TSC="$native" "$underpaint" suggest "examples/film-language/$scene.ts" --types required --json > "$first/$scene.json"
done
node --input-type=module - "$first" <<'END'
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const read = path => readFileSync(join(process.argv[2], path), "utf8");
const sdk = await import(pathToFileURL(join(process.argv[2], "film/underpaint.ts")).href);
const setup = { id: "bridge", of: "runner", size: "full", lens: 24 };
const camera = { eye: [0, -2, 1], at: [0, 0, 1], to: { eye: [0, 4, 2] }, ease: "linear" };
const shots = sdk.cut(
  { ...setup, id: "first", until: 2 },
  { ...setup, path: camera, until: 4 },
  { ...setup, id: "fixed", seconds: 1, rig: sdk.camera.rig(sdk.camera.fixed({ eye: [0, 1, 1], at: [0, 2, 3] })) },
  { ...setup, id: "route", seconds: 1, rig: sdk.camera.rig(sdk.camera.route({ offset: [0, -2, 1] })) },
);
const deck = sdk.prop("deck", { at: [0, 0], lift: -1, size: [5, 5, 1] });
const bag = sdk.held("bag", { size: [0.3, 0.3, 0.3], moves: [{ time: 3, at: [0, 1], lift: 2 }, { time: 4, at: [1, 1] }] });
const runner = sdk.actor("runner", { height: 1.7, at: [0, 0], facing: 0 }).hold(bag, { grip: "tuck", end: 2 });
const other = sdk.actor("other", { height: 1.7, at: [1, 0], facing: 0, on: deck.id, lift: 1 });
const part = sdk.part(deck, "post", { at: [0, 1], size: [1, 1, 2], lift: 1 });
const script = { id: "bridge", level: 12, props: [deck, part, bag], cast: [runner, other], shots };
const bridge = sdk.scene(script);
assert.deepEqual(sdk.scene(script), bridge);
assert.equal("level" in bridge, false);
assert.deepEqual(bridge.cast.map(p => p.lift), [12, 1]);
assert.deepEqual(bridge.props.map(p => p.lift), [11, 1, 12]);
assert.deepEqual(bridge.props[2].moves.map(k => k.lift), [14, undefined]);
assert.equal(bag.moves[0].lift, 2);
assert.equal(bridge.shots[1].from, 2);
assert.deepEqual(bridge.shots[1].path.find(k => k.time === 3).eye, [0, 1, 13.5]);
assert.deepEqual(bridge.shots[1].path[0].at, [0, 0, 13]);
assert.deepEqual(bridge.shots[2].rig.base.eye, [0, 1, 13]);
assert.deepEqual(bridge.shots[3].rig.base.offset, [0, -2, 1]);
assert.deepEqual(shots[1].path[0].at, [0, 0, 1]);
assert.deepEqual(sdk.cut({ ...setup, path: shots[1].path, seconds: 2 })[0].path, shots[1].path);
assert.throws(() => sdk.scene({ ...script, level: Infinity }), RangeError);
assert.throws(() => sdk.cut({ ...setup, seconds: 2, path: camera, move: ["push in"] }), TypeError);
assert.throws(() => sdk.way(2, 2, camera), RangeError);
const stone = sdk.scenery({ material: "stone", colour: "#8a8377" });
const run = { from: [-3, 0], to: [3, 0], width: 2, thick: 0.5, count: 3, gap: 0.1 };
const slabs = stone.floor("span", run);
assert.deepEqual(slabs.map(p => p.at), [[-2, 0], [0, 0], [2, 0]]);
assert.ok(slabs.every(p => p.facing === 90 && p.material === "stone" && p.lift === -0.5));
assert.deepEqual(slabs[0].size, [2, 1.9, 0.5]);
const wall = { at: [0, 0], size: [6, 1, 5], facing: 90, lift: -1 };
const gate = stone.gate("gate", { ...wall, opening: { width: 2, sill: 0, top: 3 } });
assert.ok(gate.every(p => p.at[0] === 0));
assert.deepEqual(gate.map(p => p.at[1]), [2, -2, 0, 0]);
assert.deepEqual(gate.map(p => [p.lift, p.size[2]]), [[-1,5], [-1,5], [3,1], [-1,1]]);
assert.throws(() => stone.floor("bad", { ...run, gap: 2 }), RangeError);
assert.throws(() => stone.floor("bad", { ...run, count: 0.5 }), RangeError);
assert.throws(() => stone.gate("bad", { ...wall, opening: { width: 6, top: 3 } }), RangeError);
const pair = { id: "save", of: [runner, other, bag], angle: "high angle", seconds: 4, lens: 24 };
const [shared] = sdk.cut(pair);
assert.deepEqual(shared.rig, sdk.camera.rig(sdk.camera.group([other, bag])));
assert.equal(shared.of, runner.id);
assert.equal(shared.size, "full");
assert.equal(shared.angle, "high angle");
assert.throws(() => sdk.cut({ ...pair, of: [runner, runner.id] }), RangeError);
assert.throws(() => sdk.cut({ ...pair, path: camera }), TypeError);
assert.throws(() => sdk.cut({ ...pair, side: "right" }), TypeError);
const pass = JSON.parse(read("pass.json"));
assert.equal(pass.types, "passed");
assert.equal(pass.status, 0);
for (const name of ["held", "shared", "insert", "fragment"]) {
  const report = JSON.parse(read(name + ".json"));
  assert.equal(report.types, "passed");
  assert.deepEqual(report.diagnostics, []);
  assert.deepEqual(report.advice.map(note => note.code), name === "insert" ? ["reaction-interrupted"] : []);
}
const haul = JSON.parse(read("haul.json"));
assert.equal(haul.status, 0);
const grip = haul.observations[0].contacts.find(c => c.kind === "wrist");
assert.equal(grip.with, "traveller");
assert.ok(grip.samples > 1 && grip.inView === grip.samples);
assert.ok(grip.maximumGapMetres <= 0.04);
assert.deepEqual(haul.advice, []);
const landing = JSON.parse(read("stride.json"));
assert.equal(landing.status, 0);
const hit = landing.observations[0].contacts[0];
assert.equal(hit.kind, "hit");
assert.equal(hit.who, "ball");
assert.equal(hit.with, "ground");
assert.equal(hit.inView, 1);
const fail = JSON.parse(read("fail.json"));
assert.equal(fail.types, "failed");
const rejected = new Set(fail.diagnostics.map(item => item.line));
const lines = read("film/rejected.ts").split(/\r?\n/);
const marker = lines.findIndex(line => line.startsWith("// Every remaining"));
assert.ok(marker > 0);
for (const [i, line] of lines.entries()) {
  if (line.trim()) assert.equal(rejected.has(i + 1), i > marker, line);
}
END

# An excluded entry and an imported helper must still be checked. Failed saves must never replay old advice.
node --input-type=module - "$underpaint" "$first" <<'END'
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { resolve, join } from "node:path";
import { createInterface } from "node:readline";
const exe = resolve(process.argv[2] + (process.platform === "win32" ? ".exe" : ""));
const folder = join(process.argv[3], "film");
const entry = join(folder, "scene.ts");
const helper = join(folder, "..", "rhythm.ts");
const source = 'import { rhythm } from "../rhythm.ts";\n' + readFileSync(entry, "utf8").replace('rhythm: "hold",', "rhythm,");
writeFileSync(entry, source);
writeFileSync(helper, 'export const rhythm = "hold";');
writeFileSync(join(folder, "tsconfig.json"), JSON.stringify({ compilerOptions: { target: "esnext", module: "nodenext", noCheck: true }, exclude: ["scene.ts"] }));
const args = ["suggest", entry, "--json", "--types", "required"];
const watch = spawn(exe, [...args, "--watch"], { stdio: ["ignore", "pipe", "inherit"], windowsHide: true });
const timeout = setTimeout(() => watch.kill(), 60000);
let count = 0;
try {
  for await (const line of createInterface({ input: watch.stdout })) {
    const { revision, report } = JSON.parse(line);
    assert.equal(revision, ++count);
    assert.equal(report.status, [0, 1, 0, 2, 0][revision - 1], line);
    if (revision === 1) writeFileSync(helper, 'export const rhythm = "hoold";');
    if (revision === 2) {
      assert.equal(report.types, "failed");
      assert.deepEqual(report.advice, []);
      writeFileSync(helper, 'export const rhythm = "fragment";');
    }
    if (revision === 3) writeFileSync(entry, 'throw new Error("broken save");\n' + source);
    if (revision === 4) writeFileSync(entry, source);
    if (revision === 5) {
      assert.deepEqual(report, JSON.parse(execFileSync(exe, args)));
      break;
    }
  }
} finally {
  clearTimeout(timeout);
  watch.kill();
}
assert.equal(count, 5);

// The compiler can be deliberately disabled. Reexports in another directory still change the film.
const choice = join(folder, "..", "choice.mjs");
writeFileSync(helper, 'export { rhythm } from "./choice.mjs";');
writeFileSync(choice, 'export const rhythm = "hold";');
const fast = spawn(exe, ["suggest", entry, "--json", "--watch", "--types", "off"],
  {stdio: ["ignore", "pipe", "inherit"], windowsHide: true});
const limit = setTimeout(() => fast.kill(), 30000);
let revisions = 0;
try {
  for await (const line of createInterface({ input: fast.stdout })) {
    const { revision, report } = JSON.parse(line);
    assert.equal(revision, ++revisions);
    assert.equal(report.types, "disabled");
    assert.equal(report.status, 0);
    assert.equal(report.observations[0].preferences.rhythm, revision === 1 ? "hold" : "fragment");
    if (revision === 2) break;
    writeFileSync(choice, 'export const rhythm = "fragment";');
  }
} finally {
  clearTimeout(limit);
  fast.kill();
}
assert.equal(revisions, 2);

// Keep the rescue performance and replace only the wide view of the lift with a face.
const { default: rescue } = await import("./examples/film-language/haul.ts");
const crop = rescue.shots.find(s => s.id === "haul");
delete crop.path;
delete crop.rig;
Object.assign(crop, {size: "close", lens: 75, operator: "dolly", angle: "eye level"});
const close = join(process.argv[3], "close.scene.json");
writeFileSync(close, JSON.stringify(rescue));
const report = JSON.parse(execFileSync(exe, ["suggest", close, "--json"]));
assert.equal(report.advice[0].code, "action-out-of-view");
assert.equal(report.advice[0].evidence.contact.kind, "wrist");
END
