#!/bin/sh
# skul v3 back-access mockups on the neck: row 1 = twist-lock back shell (4), row 2 = hinged crown (2).
# columns: closed side, closed back 3/4, open back 3/4, open side -> desk/renders/skul3-access.png
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
MAT='[material "black" 0.07 0.07 0.075 0.0 0.55] [material "anod" 0.06 0.06 0.065 0.9 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02] [material "orange" 1.0 0.26 0.0 0.0 0.45]'
SZ3=50.0; PZ=41.5
{ "$PY" desk/skul3_loon.py $SZ3 $PZ; "$PY" desk/tilt_loon.py 24 23; } > "$tmp/lets" 2>/dev/null
H() { echo "[root [translate -4.0 0.0 $SZ3 $1] \"$2\"]"; }
base() { echo "$MAT"; cat "$tmp/lets"; echo '[root tm-foot "black"] [root tm-neck-lo "black"] [root tm-neck-hi "black"] [root tm-chuk-top "anod"]'
  H s3-pbez anod; H s3-plens lens; }
# 4 closed / open (back shell turned 15 deg about x, pulled 45 back; ring orange so it reads)
{ base; H s3-front4 black; H s3-back4 black; H s3-ring4 orange; } > "$tmp/a.loon"
{ base; H s3-front4 black; H s3-ring4 orange
  H "[translate -45 0 0 [translate 0 0 92 [rotate 15 0 0 [translate 0 0 -92 s3-back4]]]]" black; } > "$tmp/b.loon"
# 2 closed / open (crown swung 80 deg back about the hinge)
HX=-73.736; HZ=106.0
{ base; H s3-low2 black; H s3-top2 black; } > "$tmp/c.loon"
{ base; H s3-low2 black; H "[translate $HX 0 $HZ [rotate 0 -80 0 [translate ${HX#-} 0 -$HZ s3-top2]]]" black; } > "$tmp/d.loon"
for f in a b c d; do (cd "$tmp" && "$V" export $f.loon $f.vcad >/dev/null 2>&1); done
r() { "$R" "$tmp/$1.vcad" --photoreal --azimuth=$2 --elevation=12 --size 700 --fill 0.8 -o "$tmp/$1-$2.png" >/dev/null; }
r a 90; r a 150; r b 150; r b 90; r c 90; r c 150; r d 150; r d 90
magick "$tmp"/a-90.png "$tmp"/a-150.png "$tmp"/b-150.png "$tmp"/b-90.png +append "$tmp/r1.png"
magick "$tmp"/c-90.png "$tmp"/c-150.png "$tmp"/d-150.png "$tmp"/d-90.png +append "$tmp/r2.png"
magick "$tmp/r1.png" "$tmp/r2.png" -append desk/renders/skul3-access.png; echo done
