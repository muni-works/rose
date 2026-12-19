#!/bin/sh
# skul v3 form study vs the locked v2 egg (tag skul-v2), mini scale, matte black, no neck.
# rows: v2, v3-plain (v2 face on the v3 form), v3; columns: front, side, 3/4, back 3/4 -> desk/renders/skul3-study.png
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
MAT='[material "black" 0.07 0.07 0.075 0.0 0.55] [material "anod" 0.06 0.06 0.065 0.9 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02]'
{ echo "$MAT"; "$PY" desk/egg_loon.py; for p in egg-crown:black egg-face:black egg-bezels:anod egg-lenses:lens; do echo "[root ${p%%:*} \"${p##*:}\"]"; done; } > "$tmp/v2.loon"
{ echo "$MAT"; "$PY" desk/skul3_loon.py; echo '[root s3-head "black"] [root s3-lenses "lens"]'; } > "$tmp/v3.loon"
{ echo "$MAT"; "$PY" desk/skul3_loon.py; echo '[root s3-plain "black"] [root s3-pbez "anod"] [root s3-plens "lens"]'; } > "$tmp/v3p.loon"
for v in v2 v3p v3; do (cd "$tmp" && "$V" export $v.loon $v.vcad >/dev/null 2>&1)
  for a in 0 90 35 150; do "$R" "$tmp/$v.vcad" --photoreal --azimuth=$a --elevation=5 --size 700 --fill 0.78 -o "$tmp/$v-$a.png" >/dev/null; done
  magick "$tmp/$v"-0.png "$tmp/$v"-90.png "$tmp/$v"-35.png "$tmp/$v"-150.png +append "$tmp/$v.png"; done
mkdir -p desk/renders; magick "$tmp/v2.png" "$tmp/v3p.png" "$tmp/v3.png" -append desk/renders/skul3-study.png; echo done
