#!/bin/sh
# frog v2 renders (FROZEN: renders the committed v2 .loon in frog/out; the generator frog.py was deleted).
# r8 renders will come from the Loon models. Every image is a render, not a photo -> frog/renders/*.png.
# Same renderer, photoreal style and studio as body/renders/body-node and head/node_render.sh.
set -e
V=${VCAD:-vcad}
cd "$(dirname "$0")/out"
mkdir -p ../renders
rm -f ../renders/frog-34.png ../renders/frog-side.png ../renders/frog-front.png ../renders/frog-back-34.png
while IFS='|' read -r v name az el sz; do
  [ -z "$v" ] && continue
  if [ "$v" = lineup ]; then f=frog-lineup.loon; else f=$v/frog-$v.loon; fi
  "$V" render "$f" --photoreal --camera "$az,$el" --size "$sz" --fill 0.82 -o "../renders/frog-$v-$name.png" >/dev/null 2>&1
  echo "frog/renders/frog-$v-$name.png"
done <<'X'
pro|34|35|14|1200x900
pro|side|90|3|1200x980
pro|front|0|6|792x1200
pro|back-34|215|18|1129x1200
mini|34|35|14|1200x1159
max|34|35|14|1200x1105
lineup|34|28|10|1200x658
X
