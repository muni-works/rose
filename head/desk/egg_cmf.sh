#!/bin/sh
# skul egg (print geometry, desk/egg.py) in the two product colourways: all-black, and white with black joints
# (collar, lens bezels black; one muni-orange ring at the neck). -> desk/renders/egg-cmf.png
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; "$PY" desk/egg.py "$tmp" >/dev/null; "$PY" desk/egg_lymb.py "$tmp" >/dev/null
I() { echo "[import-mesh \"$tmp/$1.stl\" :units \"mm\"]"; }
MAT='[material "black" 0.07 0.07 0.075 0.0 0.55] [material "white" 0.84 0.84 0.82 0.0 0.5] [material "orange" 1.0 0.26 0.0 0.0 0.45]
[material "anod" 0.06 0.06 0.065 0.9 0.35] [material "puck" 0.62 0.6 0.56 0.0 0.65] [material "lens" 0.01 0.012 0.02 0.2 0.02] [material "glow" 1.0 0.55 0.2 0.0 0.3]'
v() { echo '[use node [node-puck on-desk]]'; echo "$MAT"
  echo "[root [on-desk $(I egg-crown)] \"$1\"] [root [on-desk $(I egg-face)] \"$1\"] [root [on-desk $(I egg-bezels)] \"anod\"] [root [on-desk $(I egg-lenses)] \"lens\"]"
  echo "[root [on-desk $(I el-mouth)] \"glow\"] [root [on-desk [translate 0.0 0.0 -6.0 $(I el-collar)]] \"anod\"] [root [on-desk [translate 0.0 0.0 -6.0 $(I el-ring)]] \"orange\"] [root node-puck \"puck\"]"; }
v black > "$tmp/a.loon"; v white > "$tmp/b.loon"
for f in a b; do (cd "$tmp" && "$V" export $f.loon $f.vcad >/dev/null)
  "$R" "$tmp/$f.vcad" --photoreal --azimuth=30 --elevation=8 --size 1000 --fill 0.78 --auto-aspect -o "$tmp/$f.png" >/dev/null
  "$R" "$tmp/$f.vcad" --photoreal --azimuth=150 --elevation=12 --size 1000 --fill 0.78 --auto-aspect -o "$tmp/${f}r.png" >/dev/null; done
magick "$tmp/a.png" "$tmp/ar.png" "$tmp/b.png" "$tmp/br.png" -resize x800 +append desk/renders/egg-cmf.png; echo done
