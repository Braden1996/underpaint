#!/usr/bin/env bash
# Films every take of our own app into a folder: scripts/takes.sh <folder> [--draft]. It needs the desk that scripts/site.sh builds, Chrome 157 or later, and ffmpeg.
set -euo pipefail

folder="${1:?name the folder for the recordings}"
shift
test -s .sergeant/out/underpaint/marketing/desk/index.html || scripts/site.sh
for take in play-a-scene walk-round storyboard; do
  bun packages/runtimes/overpaint/src/main.effect.ts record "packages/libraries/typescript/pure/takes/src/$take.ts" "$folder" "$@"
done
