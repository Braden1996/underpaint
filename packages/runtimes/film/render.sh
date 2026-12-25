# render.sh <scenes> <out>: every layer that the composite needs, as numbered frames.
S=$1; O=$2; U=${U:-underpaint}; mkdir -p $O; export BARE=1
SPAN=0-6,16.6-23.2 BLOBS=1 WET=.85 $U animatic $S/interview.ts $O/int &
SPAN=0-6,16.6-23.2 LAYER=aov BLOBS=1 $U animatic $S/interview.ts $O/int-aov; wait
SPAN=0-4 $U animatic $S/train.ts $O/train
SPAN=0-4 LAYER=aov $U animatic $S/train.ts $O/train-aov
SPAN=0-4 LAYER=aov BLOBS=1 $U animatic $S/train.ts $O/clay-aov
SPAN=0-4 LAYER=clay $U animatic $S/train.ts $O/clay
echo DONE
