#!/bin/sh
# skul on its desk neck (2026-12-18): weighted foot (USB-C PD in at the back) -> yaw drum -> pitch drum on a yoke ->
# chuk collar + orange ring -> egg. The neck is rose's own 2-DoF neck module reused; skul stays a passive head.
# -> desk/renders/desk-neck.png (black 3/4, white 3/4, side looking up, back with USB-C)
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
"$PY" desk/egg.py "$tmp" >/dev/null; "$PY" desk/egg_lymb.py "$tmp" >/dev/null
I() { echo "[import-mesh \"$tmp/$1.stl\" :units \"mm\"]"; }
MAT='[material "black" 0.07 0.07 0.075 0.0 0.55] [material "white" 0.84 0.84 0.82 0.0 0.5] [material "orange" 1.0 0.26 0.0 0.0 0.45]
[material "anod" 0.06 0.06 0.065 0.9 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02] [material "port" 0.0 0.0 0.0 0.0 0.9]'
PZ=74.0   # pitch axis height
nk() { # $1 shell colour, $2 pitch deg
  echo "$MAT"
  echo "[root [translate 0.0 0.0 0.0 [cylinder 52.0 18.0]] \"$1\"]"                                   # foot Ø104 x 18, steel slug inside
  echo "[root [translate -53.0 -4.5 6.0 [cube 4.0 9.0 3.2]] \"port\"]"                               # USB-C receptacle at the back
  echo "[root [translate 0.0 0.0 18.0 [cylinder 30.0 26.0]] \"anod\"]"                                # yaw drum (RS00)
  echo "[root [translate 0.0 0.0 44.0 [cylinder 22.0 6.0]] \"$1\"]"
  echo "[root [translate -11.0 -33.0 50.0 [cube 22.0 66.0 6.0]] \"$1\"]"                               # yoke bridge
  echo "[root [translate -11.0 -33.0 50.0 [cube 22.0 6.0 30.0]] \"$1\"] [root [translate -11.0 27.0 50.0 [cube 22.0 6.0 30.0]] \"$1\"]"
  echo "[root [translate 0.0 27.0 $PZ [rotate 90.0 0.0 0.0 [cylinder 24.0 54.0]]] \"anod\"]"         # pitch drum (RS00) between the cheeks
  echo "[root [translate 0.0 0.0 $PZ [rotate 0.0 $2 0.0 [translate 0.0 0.0 -$PZ [union"
  echo "   [translate 0.0 0.0 96.0 [cylinder 31.0 3.0]] [translate 0.0 0.0 99.0 [cylinder 28.0 3.0]]]]]] \"anod\"]"
  echo "[root [translate 0.0 0.0 $PZ [rotate 0.0 $2 0.0 [translate 0.0 0.0 -$PZ [translate 0.0 0.0 96.0 $(I el-ring)]]]] \"orange\"]"
  echo "[root [translate 0.0 0.0 $PZ [rotate 0.0 $2 0.0 [translate 0.0 0.0 -$PZ [translate 0.0 0.0 82.0 [cylinder 14.0 14.0]]]]] \"anod\"]"   # pitch output stem -> chuk
  for p in egg-crown egg-face; do echo "[root [translate 0.0 0.0 $PZ [rotate 0.0 $2 0.0 [translate -4.0 0.0 28.0 $(I $p)]]] \"$1\"]"; done
  for p in egg-bezels:anod egg-lenses:lens; do echo "[root [translate 0.0 0.0 $PZ [rotate 0.0 $2 0.0 [translate -4.0 0.0 28.0 $(I ${p%%:*})]]] \"${p##*:}\"]"; done; }
nk black 0.0 > "$tmp/a.loon"; nk white 0.0 > "$tmp/b.loon"; nk black -14.0 > "$tmp/c.loon"
for f in a b c; do (cd "$tmp" && "$V" export $f.loon $f.vcad >/dev/null); done
"$R" "$tmp/a.vcad" --photoreal --azimuth=30 --elevation=8 --size 1000 --fill 0.8 --auto-aspect -o "$tmp/1.png" >/dev/null
"$R" "$tmp/b.vcad" --photoreal --azimuth=30 --elevation=8 --size 1000 --fill 0.8 --auto-aspect -o "$tmp/2.png" >/dev/null
"$R" "$tmp/c.vcad" --photoreal --azimuth=90 --elevation=4 --size 1000 --fill 0.8 --auto-aspect -o "$tmp/3.png" >/dev/null
"$R" "$tmp/a.vcad" --photoreal --azimuth=180 --elevation=10 --size 1000 --fill 0.8 --auto-aspect -o "$tmp/4.png" >/dev/null
magick "$tmp"/[1-4].png -resize x800 +append desk/renders/desk-neck.png; echo done
