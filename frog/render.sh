#!/bin/sh
# frog renders (every one a render, not a photo) -> frog/renders/*.png. Run from the repo root after frog.py.
# Same renderer, photoreal style and studio as body/renders/body-node and head/node_render.sh.
set -e
R=${VCAD_RENDER:-$HOME/Developer/rana/tools/vcad-render-bin}
cd "$(dirname "$0")/out"
mkdir -p ../renders
rm -f ../renders/frog-34.png ../renders/frog-side.png ../renders/frog-front.png ../renders/frog-back-34.png
while IFS='|' read -r v name az el; do
  [ -z "$v" ] && continue
  if [ "$v" = lineup ]; then f=frog-lineup.loon; else f=$v/frog-$v.loon; fi
  "$R" "$f" --photoreal --azimuth="$az" --elevation="$el" --size 1200 --fill 0.82 --auto-aspect -o "../renders/frog-$v-$name.png" >/dev/null 2>&1
  echo "frog/renders/frog-$v-$name.png"
done <<'X'
pro|34|35|14
pro|side|90|3
pro|front|0|6
pro|back-34|215|18
mini|34|35|14
max|34|35|14
lineup|34|28|10
X
