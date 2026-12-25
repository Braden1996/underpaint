#!/usr/bin/env bash
# Builds the whole public site into .sergeant/out/underpaint/marketing: its pages, and under /desk/ the real desk with three example films, which visitors can use.
set -euo pipefail

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-.sergeant/work/cargo}"
cargo build --release --package underpaint_cli --locked
underpaint="$CARGO_TARGET_DIR/release/underpaint"
sgt build @underpaint/marketing @underpaint/renderer

# The desk shows the name of the folder as the title of the movie.
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir "$work/Three examples"
"$underpaint" convert examples/gate.scene.json "$work/Three examples/1-gate.scene.json"
"$underpaint" convert examples/letter.scene.json "$work/Three examples/2-letter.scene.json"
"$underpaint" convert examples/last-train.ts "$work/Three examples/3-last-train.scene.json"

desk=.sergeant/out/underpaint/marketing/desk
rm -rf "$desk"
mkdir -p "$desk"
cp -R .sergeant/out/underpaint/renderer/. "$desk"
"$underpaint" desk "$work/Three examples" "$desk"
test -s "$desk/index.html" && test -s "$desk/scenes.json"
