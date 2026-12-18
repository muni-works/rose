#!/bin/sh
# skul stack, neck flipped (Cam 2026-12-18): the egg pans on its own internal yaw RS00. Below it a short TILT MODULE
# with a chuk on BOTH ends: the top one takes skul, the bottom one hot-swaps onto a desk foot or a rose body's neck chuk.
#   desk foot  z 0..10   (Ø104 weighted disc, chuk female on top)
#   tilt module z 10..84: bottom chuk 10..16, soft drum Ø59 (RS00, axis y) at PZ 47, saddle yoke, top chuk 80..84
#   skul        z 84..   (orange ring at the top chuk = lymb's tool-end ring)
# -> desk/renders/desk-neck.png (black 3/4, white 3/4, side pitched up, exploded: foot / tilt module / skul)
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
"$PY" desk/egg.py "$tmp" >/dev/null; "$PY" desk/tilt_module.py "$tmp" >/dev/null; "$PY" desk/egg_lymb.py "$tmp" >/dev/null
I() { echo "[import-mesh \"$tmp/$1.stl\" :units \"mm\"]"; }
MAT='[material "black" 0.07 0.07 0.075 0.0 0.55] [material "white" 0.84 0.84 0.82 0.0 0.5] [material "orange" 1.0 0.26 0.0 0.0 0.45]
[material "anod" 0.06 0.06 0.065 0.9 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02]'
PZ=41.5; SZ=73.0; RZ=64.0   # EduLite 05 drum (tilt_module.py default)
P() { echo "[translate 0.0 0.0 $PZ [rotate 0.0 $1 0.0 [translate 0.0 0.0 -$PZ $2]]]"; }   # about the pitch axis
nk() { # $1 colour, $2 pitch, $3 module lift, $4 skul lift (exploded offsets); module = desk/tilt_module.py
  echo "$MAT"
  echo "[root $(I tm-foot) \"$1\"]"
  echo "[root [translate 0.0 0.0 $3 $(I tm-chuk-bot)] \"anod\"] [root [translate 0.0 0.0 $3 $(I tm-base)] \"$1\"] [root [translate 0.0 0.0 $3 $(I tm-caps)] \"anod\"]"
  echo "[root [translate 0.0 0.0 $3 $(P $2 "$(I tm-yoke)")] \"$1\"] [root [translate 0.0 0.0 $3 $(P $2 "$(I tm-chuk-top)")] \"anod\"]"
  echo "[root [translate 0.0 0.0 [+ $3 $4] $(P $2 "[translate 0.0 0.0 $RZ $(I el-ring)]")] \"orange\"]"
  for p in egg-crown:$1 egg-face:$1 egg-bezels:anod egg-lenses:lens; do
    echo "[root [translate 0.0 0.0 [+ $3 $4] $(P $2 "[translate -4.0 0.0 $SZ $(I ${p%%:*})]")] \"${p##*:}\"]"; done; }
nk black 0.0 0.0 0.0 > "$tmp/a.loon"; nk white 0.0 0.0 0.0 > "$tmp/b.loon"; nk black -20.0 0.0 0.0 > "$tmp/c.loon"; nk black 0.0 40.0 60.0 > "$tmp/d.loon"
for f in a b c d; do (cd "$tmp" && "$V" export $f.loon $f.vcad >/dev/null); done
"$R" "$tmp/a.vcad" --photoreal --azimuth=30 --elevation=8 --size 1000 --fill 0.8 --auto-aspect -o "$tmp/1.png" >/dev/null
"$R" "$tmp/b.vcad" --photoreal --azimuth=30 --elevation=8 --size 1000 --fill 0.8 --auto-aspect -o "$tmp/2.png" >/dev/null
"$R" "$tmp/c.vcad" --photoreal --azimuth=90 --elevation=4 --size 1000 --fill 0.8 --auto-aspect -o "$tmp/3.png" >/dev/null
"$R" "$tmp/d.vcad" --photoreal --azimuth=40 --elevation=10 --size 1000 --fill 0.8 --auto-aspect -o "$tmp/4.png" >/dev/null
magick "$tmp"/[1-4].png -resize x800 +append desk/renders/desk-neck.png; echo done
