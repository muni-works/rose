#!/bin/sh
# frog renders (every one a render, not a photo) -> frog/renders/*.png. Run from the repo root after frog.py.
# Same renderer and photoreal style as body/renders/body-node and head/node_render.sh.
set -e
R=${VCAD_RENDER:-$HOME/Developer/rana/tools/vcad-render-bin}
cd "$(dirname "$0")/out"
mkdir -p ../renders
while IFS='|' read -r name az el; do
  [ -z "$name" ] && continue
  "$R" frog.loon --photoreal --azimuth="$az" --elevation="$el" --size 1200 --fill 0.8 --auto-aspect -o "../renders/frog-$name.png" >/dev/null
  echo "frog/renders/frog-$name.png"
done <<'X'
34|35|14
side|90|3
front|0|6
back-34|215|18
X
