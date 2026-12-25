#!/usr/bin/env bash
# Draws the frames that the site shows of the broken scene and of the repaired one, writes down what the check says, and writes where the bodies of the opening are. Run it when a scene, the check or the renderer changes.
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
  "$underpaint" still examples/gate/gate-broken.ts "$second" "$drawn/broken-$second-blobs.png" --guide plain
  "$underpaint" still examples/gate/gate.ts "$second" "$drawn/repaired-$second-blobs.png" --guide plain
done
for frame in "$drawn"/*.png; do
  ffmpeg -loglevel error -y -i "$frame" -quality 82 "$site/assets/frames/$(basename "$frame" .png).webp"
done

# The opening of the site shows the first 5.2 seconds, twelve times a second: for each part of a body its two ends, and how thick they are.
"$underpaint" desk examples/the-part.ts "$drawn/desk"
jq --compact-output '
def short: . * 1000 | round / 1000;
.[0] as $track
| [ $track.parts | to_entries[] | .key as $who
    | { parts: .value,
        thick: [ range(.value | length) as $part | [3, 7] | map($track.frames[0].people[$who][$part * 8 + .]) ],
        moments: [ range(0; 63) as $at | $track.frames[$at].people[$who] | to_entries
                   | map(select(.key % 4 != 3) | .value | short) ] } ]
' "$drawn/desk/the-part.ts/tracks.json" > "$site/stage/dressed.json"
