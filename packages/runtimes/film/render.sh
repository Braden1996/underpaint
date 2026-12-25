# render.sh <scenes> <out>: every layer that the composite needs, as numbered frames.
S=$1; O=$2; U=${U:-underpaint}; mkdir -p $O; export BARE=1
SPAN=0-6,16.6-23.2 BLOBS=1 WET=.85 $U animatic $S/interview.ts $O/int &
SPAN=0-6,16.6-23.2 LAYER=aov BLOBS=1 $U animatic $S/interview.ts $O/int-aov; wait
$U animatic $S/train.ts $O/train
LAYER=aov $U animatic $S/train.ts $O/train-aov
LAYER=aov BLOBS=1 $U animatic $S/train.ts $O/clay-aov
LAYER=clay $U animatic $S/train.ts $O/clay
echo DONE
