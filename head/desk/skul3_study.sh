#!/bin/sh
# skul v3-plain (v2 face on the human-head form) on the pan/tilt neck, vs the locked v2 egg (tag skul-v2). Mini scale.
# rows: v2, v3-plain; columns: front, side, 3/4, back 3/4, nodded 45 down -> desk/renders/skul3-study.png
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
MAT='[material "black" 0.07 0.07 0.075 0.0 0.55] [material "anod" 0.06 0.06 0.065 0.9 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02]'
PZ=41.5; SZ=85.0; SZ3=${SZ3:-50.0}   # v3 head foot sits low: the tilt drum is inside the skull
P() { echo "[translate 0.0 0.0 $PZ [rotate 0.0 $1 0.0 [translate 0.0 0.0 -$PZ $2]]]"; }
st() { # $1 head parts (name:mat ...), $2 pitch, $3 head foot z
  echo "$MAT"; cat "$tmp/lets"
  echo '[root tm-foot "black"] [root tm-neck-lo "black"]'
  echo "[root $(P $2 tm-neck-hi) \"black\"] [root $(P $2 tm-chuk-top) \"anod\"]"
  for p in $1; do echo "[root $(P $2 "[translate -4.0 0.0 $3 ${p%%:*}]") \"${p##*:}\"]"; done; }
{ "$PY" desk/egg_loon.py; "$PY" desk/skul3_loon.py $SZ3 $PZ; "$PY" desk/tilt_loon.py 24 23; } > "$tmp/lets"
V2="egg-crown:black egg-face:black egg-bezels:anod egg-lenses:lens"; V3="s3-plain:black s3-pbez:anod s3-plens:lens"
st "$V2" 0.0 $SZ > "$tmp/v2.loon"; st "$V2" 45.0 $SZ > "$tmp/v2n.loon"; st "$V3" 0.0 $SZ3 > "$tmp/v3.loon"; st "$V3" 45.0 $SZ3 > "$tmp/v3n.loon"
for v in v2 v2n v3 v3n; do (cd "$tmp" && "$V" export $v.loon $v.vcad >/dev/null 2>&1); done
for v in v2 v3; do
  for a in 0 90 35 150; do "$R" "$tmp/$v.vcad" --photoreal --azimuth=$a --elevation=5 --size 700 --fill 0.8 -o "$tmp/$v-$a.png" >/dev/null; done
  "$R" "$tmp/${v}n.vcad" --photoreal --azimuth=60 --elevation=5 --size 700 --fill 0.8 -o "$tmp/$v-n.png" >/dev/null
  magick "$tmp/$v"-0.png "$tmp/$v"-90.png "$tmp/$v"-35.png "$tmp/$v"-150.png "$tmp/$v"-n.png +append "$tmp/$v.png"; done
mkdir -p desk/renders; magick "$tmp/v2.png" "$tmp/v3.png" -append desk/renders/skul3-study.png; echo done
