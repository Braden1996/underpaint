#!/usr/bin/env bash
# render.sh <scenes> <out> [<part>...]: every layer that the composite needs, as numbered frames.
S=$1; O=$2; shift 2; U=${U:-underpaint}; mkdir -p "$O"; export BARE=1
draw() { "$U" animatic "$S/$1.ts" "$O/$2"; }
part() {
  case $1 in
    int) BLOBS=1 WET=.85 draw interview int ;;
    int-aov) LAYER=aov BLOBS=1 draw interview int-aov ;;
    train) FINE=1 SPAN=0-4 draw train train; FINE=1 SPAN=0-4 LAYER=aov draw train train-aov; FINE=1 SPAN=0-4 LAYER=clay draw train clay ;;
    fail) FAIL=1 SPAN=0.8-5.4 LAYER=clay draw train fail ;;
    run) SPAN=0-6 draw run run; SPAN=0-6 LAYER=aov draw run run-aov; SPAN=0-6 LAYER=clay draw run run-clay ;;
    wall) SPAN=1.6-4.6 draw wall wall; SPAN=1.6-4.6 LAYER=aov draw wall wall-aov; SPAN=1.6-4.6 LAYER=clay draw wall wall-clay ;;
    wrong) WRONG=1 SPAN=0-4.2 LAYER=clay draw wall wrong-0
      for v in 1 2 3 4; do WRONG=1 VIEW=$v SPAN=2.9-4.2 LAYER=clay draw wall "wrong-$v"; done ;;
  esac
}
for p in ${*:-int int-aov train fail run wall wrong}; do part "$p"; done
echo "DONE $*"
