#!/usr/bin/env bash
# Writes what the site needs to play examples/western/crossing.ts: the set, every moment of the walk, and what the check says for each lane that the slider stops at. Run it when that scene, the check or the renderer changes.
set -euo pipefail

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-.sergeant/work/cargo}"
cargo build --release --package underpaint_cli --locked
underpaint="$CARGO_TARGET_DIR/release/underpaint"
scene=examples/western/crossing.ts
drawn="$(mktemp -d)"
# The copies stand beside the scene, because they import what it imports.
copy="examples/western/.lane.ts"
trap 'rm -rf "$drawn" "$copy"' EXIT

for tenth in $(seq -20 20); do
  lane="$(jq --null-input "$tenth / 10")"
  sed "s/^const lane = .*/const lane = $lane;/" "$scene" > "$copy"
  "$underpaint" check "$copy" --json > "$drawn/found.json" || test $? -eq 1
  jq --compact-output --argjson lane "$lane" '{ lane: $lane, found: map({ rule, at, message, fix }) }' "$drawn/found.json"
done | jq --slurp '.' > "$drawn/lanes.json"

"$underpaint" desk "$scene" "$drawn/desk"
# Only she and her hat move, so the rest of the set is written down once.
jq --compact-output --slurpfile tracks "$drawn/desk/crossing.ts/tracks.json" --slurpfile lanes "$drawn/lanes.json" '
def short: . * 1000 | round / 1000;
($tracks[0][0]) as $track
| (.scene.props | to_entries | map(select(.value.on != null and (.value.on | startswith("ruth"))) | .key)) as $worn
| { set: { script, scene: (.scene | { picture, ground, props, cast: (.cast | map(del(.actions))), shots: (.shots | map({ id, of })) }),
           shots: (.shots | map({ id, start, end, sights: [] })), people, air },
    parts: $track.parts[0], worn: $worn,
    camera: $track.frames[0].camera,
    props: ($track.frames[0].props | map(map(short))),
    moments: ($track.frames | map([.people[0], .skirts[0], (.props as $all | $worn | map($all[.]) | add)] | map(map(short)))),
    lanes: $lanes[0] }
' "$drawn/desk/crossing.ts/desk.json" > packages/runtimes/marketing/src/data/crossing.json
