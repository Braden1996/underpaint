#!/usr/bin/env bash
# Starts the real desktop app, opens movies in it, and breaks its pages. `sgt build` comes first.
set -euo pipefail

scripts=packages/runtimes/underpaint-main/scripts
screen=()
system=$(uname)
if [ "$system" = Linux ]; then
  # A screen that nobody sees, and a bus of its own, so that no other running copy of the app answers.
  export LIBGL_ALWAYS_SOFTWARE=1
  screen=(xvfb-run --auto-servernum dbus-run-session --)
fi
for test in real broken; do
  ${screen[@]+"${screen[@]}"} bun run --no-env-file "$scripts/$test.effect.ts"
done
