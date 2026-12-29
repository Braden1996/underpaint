#!/usr/bin/env bash
# Puts the film of the site's opening together from three films of the same seconds: the finished one, the blobs and the detailed one. They lie under each other in one file, so that they never drift apart. Films that Underpaint draws for people have a band for captions below the picture, and it is cut off here.
# Where the action is, second by second, stands in packages/runtimes/marketing/src/hero/film.ts. Change it with the film.
set -euo pipefail

if [ "$#" -ne 3 ]; then
  echo "usage: scripts/opening.sh finished.mp4 blobs.mp4 detailed.mp4" >&2
  exit 2
fi
films=packages/runtimes/marketing/src/assets/films

same="crop=iw:trunc(iw*536/1280/2)*2:0:0,scale=1280:536:flags=lanczos,setsar=1,fps=24"
ffmpeg -loglevel error -y -i "$1" -i "$2" -i "$3" -filter_complex "
[0:v]${same}[finished];[1:v]${same}[blobs];[2:v]${same}[detailed];
[finished][blobs][detailed]vstack=3:shortest=1,split[large][whole];[whole]scale=854:-2:flags=lanczos[small]" \
  -map "[large]" -an -c:v libx264 -preset slow -crf 29 -pix_fmt yuv420p -g 48 -movflags +faststart "$films/opening.mp4" \
  -map "[small]" -an -c:v libx264 -preset slow -crf 30 -pix_fmt yuv420p -g 48 -movflags +faststart "$films/opening-small.mp4"
# The still picture is there before the film is, and for whoever asked for less movement.
ffmpeg -loglevel error -y -ss 1.6 -i "$films/opening.mp4" -frames:v 1 -quality 72 "$films/opening.webp"
CRF=43 scripts/lighter.sh "$films/opening.mp4" "$films/opening-small.mp4"
