# render.sh <scenes> <out> : every layer that the composite needs
S=$1; O=$2; U=${U:-underpaint}; mkdir -p $O; export BARE=1
BLOBS=1 WET=.85 $U animatic $S/interview.ts $O/int
LAYER=aov BLOBS=1 $U animatic $S/interview.ts $O/int-aov
FINE=1 $U animatic $S/train.ts $O/train
LAYER=aov $U animatic $S/train.ts $O/train-aov
LAYER=aov BLOBS=1 $U animatic $S/train.ts $O/clay-aov
ANYWAY=1 $U pack $S/train.ts $O/clay
echo DONE
