#!/usr/bin/env bash
# logo.sh <python with bpy> <kit>: every picture of the logo being made, for turn.py. HERE is the folder with icon.py and the logo.
# Run it again when it stops: what is there already stays.
P=$1; K=$2/logo; C=$(cd "$(dirname "$0")" && pwd); W=${W:-1920}; N=${N:-48}
mkdir -p "$K/clay" "$K/glass"
# The address is not on the table before it lights up: SIGN is empty in every picture but the last.
draw() { [ -s "$4" ] || T=$2 SIGN=$3 "$P" "$C/form.py" "$1" logo "$4" "$W" "$N" >/dev/null 2>>"$K/log.txt"; }
draw glass 9 "" "$K/dark.png"; draw glass 9 1 "$K/lit.png"
python3 - <<'X' | while read -r kind at name; do draw "$kind" "$at" "" "$K/$kind/$name.png"; done
# The clay moves in steps of a twelfth. The glass is smooth while the camera turns, and after that a twelfth is enough.
clay, turn, still = [("clay", f / 12) for f in range(52)], [("glass", f / 24) for f in range(70, 138)], [("glass", f / 12) for f in range(69, 117)]
# The coarse version of everything first, so that a look at the whole is possible early.
for kind, at in turn[::2] + clay[::2] + still[::4] + turn[1::2] + clay[1::2] + still[2::4] + still[1::2]:
    print(kind, f"{at:.4f}", f"{round(at * 1000):05d}")
X
echo DONE
