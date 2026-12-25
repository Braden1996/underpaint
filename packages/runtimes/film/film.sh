#!/usr/bin/env bash
# film.sh <layers> <stills> <voices> <effects> <out.mp4> [<parts>]: some parts at once, then one file with its sound.
set -e
cd "$(dirname "$0")"
L=$1 STILLS=$2 VOICES=$3 FX=$4 OUT=$5 PARTS=${6:-4} END=100.2 T=$(mktemp -d)
# Twelve pieces, so that a slow stretch does not keep one worker busy while the others wait.
for i in $(seq 0 11); do awk -v i="$i" -v end="$END" 'BEGIN { print i, i * 8.375, i == 11 ? end : (i + 1) * 8.375 }'; done |
  OMP_NUM_THREADS=1 xargs -P "$PARTS" -L1 sh -c 'python3 compose/cut.py "$0" "$1" fonts "$2/$3.mp4" 1920 "$4" "$5"' "$L" "$STILLS" "$T"
python3 compose/score.py "$VOICES" "$FX" "$T/sound.wav"
for i in $(seq 0 11); do echo "file '$T/$i.mp4'"; done > "$T/list"
ffmpeg -y -v error -f concat -safe 0 -i "$T/list" -i "$T/sound.wav" -map 0:v -map 1:a -c:v copy -c:a aac -b:a 256k -movflags +faststart -shortest "$OUT"
rm -r "$T"
