#!/usr/bin/env bash
# film.sh <layers> <still> <sounds> <effects> <cast> <out.mp4>: four parts at once, then one file with its sound.
set -e
cd "$(dirname "$0")"
L=$1 STILL=$2 SOUND=$3 FX=$4 CAST=$5 OUT=$6 T=$(mktemp -d)
cuts=(0 6.9 12.5 17.5 28.4)
for i in 0 1 2 3; do OMP_NUM_THREADS=1 python3 compose/leap.py "$L" "$STILL" fonts "$T/$i.mp4" 1920 "${cuts[$i]}" "${cuts[$((i + 1))]}" & done
python3 compose/mix.py "$SOUND" "$FX" "$CAST" "$T/sound.wav"
wait
for i in 0 1 2 3; do echo "file '$T/$i.mp4'"; done > "$T/list"
ffmpeg -y -v error -f concat -safe 0 -i "$T/list" -i "$T/sound.wav" -map 0:v -map 1:a -c:v copy -c:a aac -b:a 256k -movflags +faststart -shortest "$OUT"
