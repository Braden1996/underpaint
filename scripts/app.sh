#!/usr/bin/env bash
# Starts the real desktop app and opens movies in it. `sgt build` comes first.
set -euo pipefail

real=(bun run --no-env-file packages/runtimes/underpaint-main/scripts/real.effect.ts)
if [ "$(uname)" = Linux ]; then
  # A screen that nobody sees, and a bus of its own, so that no other running copy of the app answers.
  export LIBGL_ALWAYS_SOFTWARE=1
  exec xvfb-run --auto-servernum dbus-run-session -- "${real[@]}"
fi
exec "${real[@]}"
