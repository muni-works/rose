#!/bin/sh
# Desk-agent renders of the locked node v1.21 head on its 12° desk puck, plus the two desk
# additions from DESK.md: a camera shutter slider over the chin windows and a mic-mute slider
# on the back beside the USB-C. Renders only (nothing here is built) -> desk/renders/*.png.
# Run from head/: sh desk/desk_render.sh  (needs fab/node/*.stl from node_print.py)
set -e
R=${VCAD_RENDER:-${CARGO_TARGET_DIR:-$HOME/Developer/vcad/target}/release/vcad-render}
V=${VCAD:-$(dirname "$R")/vcad}
F=$(cd fab/node && pwd)
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd)
trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"
mkdir -p desk/renders
USE='[use node [node-glass node-face node-lenses node-puck on-desk bx]]'
MAT='[material "satin_black" 0.035 0.037 0.042 0.05 0.6] [material "bone" 0.78 0.76 0.71 0.0 0.55]
[material "glass" 0.01 0.012 0.014 0.4 0.04] [material "face" 0.72 0.95 0.76 0.0 0.5] [material "lens" 0.035 0.04 0.045 0.3 0.08]
[material "puck" 0.62 0.6 0.56 0.0 0.65] [material "shutter" 0.42 0.44 0.47 0.3 0.35] [material "mute" 0.85 0.12 0.08 0.0 0.5]'
TUB="[import-mesh \"$F/node-rear.stl\" :units \"mm\"]"
FLR="[import-mesh \"$F/node-face.stl\" :units \"mm\"]"
# shutter: the two printed sliders from node_print.py, placed by desk/place_sliders.py; mute: the switch's actuator
# standing 2 mm proud of its slot (node_print.py MUTE_Z)
PY=${PYTHON:-python3}
"$PY" desk/place_sliders.py "$tmp" >/dev/null
SL() { echo "[root [on-desk [import-mesh \"$tmp/slider-$1-l.stl\" :units \"mm\"]] \"shutter\"] [root [on-desk [import-mesh \"$tmp/slider-$1-r.stl\" :units \"mm\"]] \"shutter\"]"; }
SHUT='[let mute [bx -61.5 -3.0 49.0 -57.0 3.0 51.0]]'

scene() { # name shutter-offset
  {
    echo "$USE"; echo "$MAT"; echo "$SHUT"
    echo "[root [on-desk $TUB] \"${BODY:-satin_black}\"] [root [on-desk $FLR] \"satin_black\"]"
    echo '[root [on-desk node-glass] "glass"] [root [on-desk node-lenses] "lens"] [root node-puck "puck"]'
    [ "$2" = open ] && echo '[root [on-desk node-face] "face"]'
    SL "$2"; echo "[root [on-desk mute] \"mute\"]"
  } > "$tmp/$1.loon"
  (cd "$tmp" && "$V" export "$1.loon" "$1.vcad" >/dev/null)
}
scene open open
scene closed closed
r() { "$R" "$tmp/$1.vcad" --photoreal --azimuth="$2" --elevation="$3" --size 1400 --fill 0.72 --auto-aspect -o "desk/renders/$4.png" >/dev/null; echo "$4"; }
r open 28 9 desk-hero
r open 90 4 desk-side
r closed 0 6 desk-shutter-closed
r open 205 14 desk-back
