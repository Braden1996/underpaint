#!/usr/bin/env bash
# Draws what the site shows of the studio and of the check, all of it from examples/western: the eight cameras, the light, the set before and after it is dressed, the street from above, the board, the sound, and each fault beside its repair. Run it when one of those scenes, the check or the renderer changes. It takes a few minutes.
set -euo pipefail

export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-.sergeant/work/cargo}"
cargo build --release --package underpaint_cli --locked
underpaint="$CARGO_TARGET_DIR/release/underpaint"
site=packages/runtimes/marketing/src
scenes=examples/western
drawn="$(mktemp -d)"
# The copies stand beside the scenes, because they import what the scenes import.
trap 'rm -rf "$drawn" "$scenes"/.studio-*.ts' EXIT
mkdir -p "$site/assets/studio" "$site/assets/checks"

"$underpaint" check "$scenes/ambush.ts"
# The check ends with 1 because the scene is broken, which is the point of it.
"$underpaint" check "$scenes/ambush-broken.ts" --json > "$site/data/findings.json" || test $? -eq 1

"$underpaint" animatic "$scenes/standoff.ts" "$drawn/standoff.mp4" &
"$underpaint" animatic "$scenes/ambush.ts" "$drawn/repaired.mp4" &
wait
"$underpaint" animatic "$scenes/ambush-broken.ts" "$drawn/broken.mp4"

# A film for people has a band for captions below the picture, and it is cut off here.
picture="crop=iw:trunc(iw*536/1280/2)*2:0:0,scale=1280:536:flags=lanczos,setsar=1"
# clip <film> <start> <seconds> <name>: a part of a film, and its first frame, which stands there until the film plays.
clip() {
  ffmpeg -loglevel error -y -ss "$2" -t "$3" -i "$drawn/$1.mp4" -vf "$picture" -an -c:v libx264 -preset slow -crf 22 -pix_fmt yuv420p -movflags +faststart "$site/assets/$4.mp4"
  ffmpeg -loglevel error -y -i "$site/assets/$4.mp4" -frames:v 1 -quality 84 "$site/assets/$4.webp"
}

start=0
for camera in push-in orbit crane dolly-zoom shoulder handheld low free; do
  clip standoff "$start" 4 "studio/$camera"
  start=$((start + 4))
done
# The seconds are those of scenes/faults.ts.
clip broken 1 2.4 checks/walk-through-broken
clip repaired 1 4 checks/walk-through
clip broken 5 1.9 checks/hidden-subject-broken
clip repaired 5 3 checks/hidden-subject
clip broken 9 2.7 checks/crosses-line-broken
clip repaired 9 4 checks/crosses-line
clip broken 13 1.8 checks/out-of-picture-broken
clip repaired 13 3 checks/out-of-picture

# The sound of the scene, with its picture, and how loud it is at 120 places.
ffmpeg -loglevel error -y -t 13 -i "$drawn/repaired.mp4" -vf "$picture" -c:v libx264 -preset slow -crf 23 -pix_fmt yuv420p -c:a aac -b:a 96k -movflags +faststart "$site/assets/studio/sound.mp4"
ffmpeg -loglevel error -y -i "$site/assets/studio/sound.mp4" -frames:v 1 -quality 84 "$site/assets/studio/sound.webp"
ffmpeg -loglevel error -i "$site/assets/studio/sound.mp4" -vn -ac 1 -ar 1200 -f s16le - | od -An -v -td2 -w260 |
  awk '{ sum = 0; for (i = 1; i <= NF; i++) sum += $i * $i; print sqrt(sum / NF) }' |
  jq --slurp --compact-output 'max as $most | .[:120] | map(. / $most * 100 | round / 100)' > "$site/data/loudness.json"

# still <copy of a scene> <second> <name> [<option>...]
still() {
  local copy="$1" second="$2" name="$3"
  shift 3
  "$underpaint" still "$copy" "$second" "$drawn/$name.png" "$@"
  ffmpeg -loglevel error -y -i "$drawn/$name.png" -vf scale=1280:536 -quality 80 "$site/assets/studio/$name.webp"
}
# Nobody wears a hat here: in the empty guide it would hang in the air.
sed 's/\.\.\.hat(ruth, "#4a3324"), \.\.\.hat(cole, "#15161a"), //' "$scenes/ambush.ts" > "$scenes/.studio-set.ts"
still "$scenes/.studio-set.ts" 0.9 blockout --guide empty
still "$scenes/ambush.ts" 0.9 dressed
above='  shots: cut({ id: "above", until: 13, of: ruth, size: "wide", lens: 30, path: [{ time: 0, eye: [0.9, 4.4, 25], at: [0.9, 4.6, 0] }, { time: 13, eye: [0.9, 4.4, 25], at: [0.9, 4.6, 0] }] }),'
escaped=$(sed 's/[&/\]/\\&/g' <<< "$above")
sed -E "/^  shots: cut\(/,/^  \),/d; s/^  cast: \[ruth, cole\],/&\n$escaped/" "$scenes/ambush.ts" > "$scenes/.studio-above.ts"
still "$scenes/.studio-above.ts" 9 above
for light in 'golden|sky: "golden", haze: 0.22, sun: [318, 27]' 'day|sky: "day", haze: 0.12, sun: [318, 58]' 'dusk|sky: "dusk", haze: 0.35' 'night|sky: "night", haze: 0.3'; do
  sed "s/^  light: .*/  light: { ${light#*|} },/" "$scenes/standoff.ts" > "$scenes/.studio-${light%%|*}.ts"
  still "$scenes/.studio-${light%%|*}.ts" 9.6 "${light%%|*}"
done

# The board: nine frames, three in a row, with a gap between them.
frame=0
for shot in repaired:0.9 repaired:5.6 repaired:9.4 repaired:12 repaired:14.6 standoff:9.8 standoff:17 standoff:25.6 standoff:31.6; do
  ffmpeg -loglevel error -y -ss "${shot#*:}" -i "$drawn/${shot%%:*}.mp4" -frames:v 1 -vf "$picture,scale=416:-2" "$drawn/board-$frame.png"
  frame=$((frame + 1))
done
ffmpeg -loglevel error -y -i "$drawn/board-%d.png" -vf "tile=3x3:padding=8:margin=8:color=0x0e0f11,scale=1280:536" -frames:v 1 -quality 82 "$site/assets/studio/board.webp"

scripts/lighter.sh "$site"/assets/studio/*.mp4 "$site"/assets/checks/*.mp4
