import { expect, test } from "bun:test";

import { BOTH, command, feed, isVersion, settings, sidecar, triples } from "./plan.ts";

test("an app for both Macs is compiled twice", () => {
  expect(triples(BOTH)).toEqual(["aarch64-apple-darwin", "x86_64-apple-darwin"]);
  expect(triples("x86_64-unknown-linux-gnu")).toEqual(["x86_64-unknown-linux-gnu"]);
});

test("programs end as their system wants", () => {
  expect(sidecar("staged", "x86_64-pc-windows-msvc")).toBe("staged/underpaint-x86_64-pc-windows-msvc.exe");
  expect(command("work", "aarch64-apple-darwin")).toBe("work/aarch64-apple-darwin/release/underpaint");
});

test("an app without a key makes no updates and looks for none", () => {
  const wish = { root: "../../..", staged: "staged", version: undefined, key: undefined };
  const plain = settings(wish);
  expect(plain.bundle.createUpdaterArtifacts).toBe(false);
  expect(plain).not.toHaveProperty("plugins");
  expect(plain).not.toHaveProperty("version");
  const signed = settings({ ...wish, version: "0.1.0", key: "public" });
  expect(signed.bundle.createUpdaterArtifacts).toBe(true);
  expect(signed.plugins?.updater.pubkey).toBe("public");
});

test("only examples that run without Node go along", () => {
  const { resources } = settings({ root: "../../..", staged: "staged", version: undefined, key: undefined }).bundle;
  const files = Object.values(resources).filter((name) => name.startsWith("examples/"));
  expect(files).toHaveLength(3);
  expect(files.every((name) => name.endsWith(".scene.json") && !name.includes("broken"))).toBe(true);
});

test("both Macs are sent to one archive", () => {
  const { platforms } = feed("0.2.0", "2026-12-25T12:00:00Z", "Underpaint.app.tar.gz", "signed\n");
  expect(Object.keys(platforms)).toEqual(["darwin-aarch64", "darwin-x86_64"]);
  expect(platforms["darwin-aarch64"]).toEqual({
    signature: "signed",
    url: "https://github.com/Braden1996/underpaint/releases/download/v0.2.0/Underpaint.app.tar.gz",
  });
});

test("a release has a whole version", () => {
  expect(["0.1.0", "1.20.3"].every(isVersion)).toBe(true);
  expect(["v0.1.0", "0.1", "0.1.0-beta", undefined].some(isVersion)).toBe(false);
});
