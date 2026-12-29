#!/usr/bin/env bash
# Writes a lighter copy of films of the site, as AV1, for browsers whose machine can play that without effort: scripts/lighter.sh [<film.mp4>...]
# CRF sets how small they get, 36 by default. Without a name it takes every film that has no copy yet. The scripts that write films call this. A page keeps the first film as its fallback.
set -euo pipefail

assets="packages/runtimes/marketing/src/assets"
films=("$@")
if [ "${#films[@]}" -eq 0 ]; then
  candidates=$(find "$assets" -name '*.mp4' -not -path "$assets/av1/*" | sort)
  while IFS= read -r film; do
    [ -n "$film" ] || continue
    [ -e "$assets/av1/${film#"$assets"/}" ] || films+=("$film")
  done <<< "$candidates"
fi
for film in ${films[@]+"${films[@]}"}; do
  copy="$assets/av1/${film#"$assets"/}"
  mkdir -p "$(dirname "$copy")"
  ffmpeg -nostdin -loglevel error -y -i "$film" -map 0 -c:a copy -c:v libsvtav1 -preset 4 -crf "${CRF:-36}" -g 96 -svtav1-params tune=0 -pix_fmt yuv420p -movflags +faststart "$copy"
  size=$(wc -c < "$copy")
  original=$(wc -c < "$film")
  echo "$copy: $((size * 100 / original))% of $film"
done
