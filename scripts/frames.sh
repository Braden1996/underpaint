#!/usr/bin/env bash
# Draws the frames that the site shows of the broken scene and of the repaired one, and writes down what the check says. Run it when either scene, the check or the renderer changes.
set -euo pipefail

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-.sergeant/work/cargo}"
cargo build --release --package underpaint_cli --locked
underpaint="$CARGO_TARGET_DIR/release/underpaint"
site=packages/runtimes/marketing/src
drawn="$(mktemp -d)"
trap 'rm -rf "$drawn"' EXIT

"$underpaint" check examples/gate/gate.ts
# The check ends with 1 because the scene is broken, which is the point of it.
"$underpaint" check examples/gate/gate-broken.ts --json > "$site/data/findings.json" || test $? -eq 1

for second in 3.3 7 8.5 11 12.4 13.2; do
  "$underpaint" still examples/gate/gate-broken.ts "$second" "$drawn/broken-$second.png"
  "$underpaint" still examples/gate/gate.ts "$second" "$drawn/repaired-$second.png"
done
for frame in "$drawn"/*.png; do
  ffmpeg -loglevel error -y -i "$frame" -quality 82 "$site/assets/frames/$(basename "$frame" .png).webp"
done
