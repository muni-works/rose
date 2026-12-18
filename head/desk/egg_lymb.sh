#!/bin/sh
# lymb-language egg variants: A black, B white (black lenses), C black + mouth slot. -> renders/egg-lymb.png
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; "$PY" desk/egg_lymb.py "$tmp"
I() { echo "[import-mesh \"$tmp/$1.stl\" :units \"mm\"]"; }
MAT='[material "black" 0.07 0.07 0.075 0.0 0.55] [material "white" 0.84 0.84 0.82 0.0 0.5] [material "orange" 1.0 0.26 0.0 0.0 0.45]
[material "anod" 0.06 0.06 0.065 0.9 0.35] [material "puck" 0.62 0.6 0.56 0.0 0.65] [material "lens" 0.01 0.012 0.02 0.2 0.02] [material "glow" 1.0 0.55 0.2 0.0 0.3]'
v() { echo '[use node [node-puck on-desk]]'; echo "$MAT"
  echo "[root [on-desk $(I $1)] \"$2\"] [root [on-desk $(I el-bez)] \"anod\"] [root [on-desk $(I el-lens)] \"lens\"]"
  echo "[root [on-desk $(I el-collar)] \"anod\"] [root [on-desk $(I el-ring)] \"orange\"] [root node-puck \"puck\"] $3"; }
v el-body black "" > "$tmp/a.loon"; v el-body white "" > "$tmp/b.loon"; v el-body-mouth black "[root [on-desk $(I el-mouth)] \"glow\"]" > "$tmp/c.loon"
for f in a b c; do (cd "$tmp" && "$V" export $f.loon $f.vcad >/dev/null); "$R" "$tmp/$f.vcad" --photoreal --azimuth=28 --elevation=8 --size 1000 --fill 0.78 --auto-aspect -o "$tmp/$f.png" >/dev/null; done
i=0; for l in "A · black" "B · white" "C · black + mouth"; do i=$((i+1)); f=$(echo a b c | cut -d' ' -f$i)
  magick "$tmp/$f.png" -resize x800 -gravity south -background white -splice 0x60 -pointsize 36 -annotate +0+10 "$l" "$tmp/l$f.png"; done
magick "$tmp"/l[abc].png +append desk/renders/egg-lymb.png; echo done
