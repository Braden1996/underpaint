#!/usr/bin/env bash
# rehearse.sh <scenes> <python with bpy> <kit>: every rehearsal of the short cut in clay. `U` is an underpaint built with tools/layers.patch.
# Run it again when it stops: what is there already stays.
S=$1; P=$2; K=$3; HERE=$(cd "$(dirname "$0")" && pwd); W=${W:-1280}; N=${N:-12}
dump() { # <name> <scene> <span> [<name of the one file>]
  local to="$K/dumps/$1"; mkdir -p "$to" "$K/x"
  DUMP="$K/x" LAYER=clay BARE=1 SPAN=$3 "$U" animatic "$S/$2.ts" "$K/x/draw" >/dev/null; rm -rf "$K/x/draw"
  if [ -n "${4:-}" ]; then for f in "$K"/x/*.json; do mv "$f" "$to/$4.json"; break; done; rm -f "$K"/x/*.json; else mv "$K"/x/*.json "$to/"; fi
}
if [ ! -d "$K/dumps" ]; then
  FAIL=1 dump fail train 0.7-4.75; dump clay train 0-2.4; WRONG=1 dump wrong-0 wall 0-4.25
  for t in 1 2 3 4; do TRY=$t dump "wrong-$t" wall 2.9-4.3; done
  for n in 0 1 2 3 4 5 6 7 8 9; do u=0$(bc <<<"scale=3; x=$n/9; x*x*(3-2*x)")
    MOVED=${u/01.000/1} dump move-tower train 3.0-3.02 "$n"; WRONG=1 MOVED=${u/01.000/1} dump move-red wall 3.35-3.38 "$n"; done
fi
for d in ${ONLY:-fail clay wrong-0 wrong-1 wrong-2 wrong-3 wrong-4 move-tower move-red}; do
  case $d in fail|clay|move-tower) kind=train ;; *) kind=wall ;; esac
  case $d in move-*) export EACH=1 ;; *) export EACH=2 ;; esac
  "$P" "$HERE/rehearse.py" "$K/dumps/$d" "$K/$d" "$W" "$N" $kind
done
echo DONE
