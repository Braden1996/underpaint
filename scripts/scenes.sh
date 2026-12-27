#!/usr/bin/env bash
# Checks every good example, and a first scene as somebody who starts with Underpaint gets it: it has no faults, and its types agree.
set -euo pipefail

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-.sergeant/work/cargo}"
cargo build --package underpaint_cli --locked
underpaint="$CARGO_TARGET_DIR/debug/underpaint"

for scene in gate.scene.json letter.scene.json manners.scene.json rescue.ts last-train.ts the-rider.ts the-part.ts under-the-door.ts the-turn.ts gate/gate.ts the-key western/standoff.ts western/crossing.ts western/ambush.ts; do
  echo "examples/$scene"
  "$underpaint" check "examples/$scene"
done

first="$(mktemp -d)"
trap 'rm -rf "$first"' EXIT
"$underpaint" init "$first/film"
"$underpaint" check "$first/film/scene.ts"
bunx --package typescript@7.1.2 tsc --project "$first/film"
