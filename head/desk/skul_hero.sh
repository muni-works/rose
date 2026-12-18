#!/bin/sh
# skul v2 hero + exploded renders: the v1.21 shell (v2 shell not built yet) with real v2 internals from skul_parts.py:
# nogn (KiCad VRML, incl. Orin module), smart pack rev C, Waveshare 3.4in round display, desk shutter sliders.
# NOGN_WRL = kicad-cli pcb export vrml --units mm of electronics/nogn/board/nogn.kicad_pcb -> desk/renders/skul-*.png
# Run from head/. Point VCAD/VCAD_RENDER at working binaries.
set -e
R=${VCAD_RENDER:?set VCAD_RENDER}; V=${VCAD:?set VCAD}
F=$(cd fab/node && pwd)
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; mkdir -p desk/renders
"${PYTHON:-python3}" desk/place_sliders.py "$tmp" >/dev/null
"${PYTHON:-python3}" desk/skul_parts.py "${NOGN_WRL:?set NOGN_WRL}" "$tmp/p" >/dev/null
M() { echo "[import-mesh \"$tmp/p/$1.stl\" :units \"mm\"]"; }
USE='[use node [node-glass node-face node-lenses node-puck on-desk bx]]'
MAT='[material "satin_black" 0.035 0.037 0.042 0.05 0.6] [material "glass" 0.01 0.012 0.014 0.4 0.04]
[material "face" 0.72 0.95 0.76 0.0 0.5] [material "lens" 0.035 0.04 0.045 0.3 0.08] [material "puck" 0.62 0.6 0.56 0.0 0.65]
[material "pcb_green" 0.05 0.32 0.18 0.1 0.45] [material "cell_pack" 0.13 0.22 0.42 0.1 0.5] [material "heatsink" 0.55 0.57 0.6 0.7 0.4]
[material "shutter" 0.42 0.44 0.47 0.3 0.35] [material "gold" 0.8 0.62 0.3 0.9 0.3] [material "chip" 0.06 0.06 0.07 0.1 0.4] [material "grey" 0.4 0.4 0.42 0.3 0.4] [material "nickel" 0.7 0.7 0.68 0.9 0.3] [material "mute" 0.85 0.12 0.08 0.0 0.5]'
# v2 internals, head frame (SKUL-V2.md): nogn vertical in the mid-plane, x=-52+u z=96-v
PARTS='[let mute [bx -61.5 -3.0 49.0 -57.0 3.0 51.0]]
[let t [fn [s dx dy dz] [translate dx dy dz s]]]'
TUB="[import-mesh \"$F/node-rear.stl\" :units \"mm\"]"; FLR="[import-mesh \"$F/node-face.stl\" :units \"mm\"]"
SL="[import-mesh \"$tmp/slider-open-l.stl\" :units \"mm\"]"; SR="[import-mesh \"$tmp/slider-open-r.stl\" :units \"mm\"]"
{ echo "$USE"; echo "$MAT"; echo "$PARTS"
  echo "[root [on-desk $TUB] \"satin_black\"] [root [on-desk $FLR] \"satin_black\"]"
  echo '[root [on-desk node-glass] "glass"] [root [on-desk node-face] "face"] [root [on-desk node-lenses] "lens"] [root node-puck "puck"]'
  echo "[root [on-desk $SL] \"shutter\"] [root [on-desk $SR] \"shutter\"] [root [on-desk mute] \"mute\"]"
} > "$tmp/hero.loon"
# exploded: face forward, display half-way, pack out -y, nogn (with the Orin) stays in the rear shell
NOGN() { for b in pcb:pcb_green dark:chip metal:heatsink grey:grey gold:gold other:grey; do echo "[root [t $(M nogn-${b%%:*}) 0.0 ${1:-0.0} 0.0] \"${b#*:}\"]"; done; }
{ echo "$USE"; echo "$MAT"; echo "$PARTS"
  echo "[root $TUB \"satin_black\"] [root [t mute -30.0 0.0 0.0] \"mute\"]"; NOGN
  echo "[root [t $(M pack-cells) 0.0 -90.0 0.0] \"cell_pack\"] [root [t $(M pack-nickel) 0.0 -90.0 0.0] \"nickel\"] [root [t $(M pack-pcb) 0.0 -70.0 0.0] \"pcb_green\"]"
  echo "[root [t $(M disp-body) 80.0 0.0 0.0] \"heatsink\"] [root [t $(M disp-hdmi) 80.0 0.0 0.0] \"chip\"] [root [t $(M disp-glass) 95.0 0.0 0.0] \"glass\"]"
  echo "[root [t $FLR 170.0 0.0 0.0] \"satin_black\"] [root [t node-glass 170.0 0.0 0.0] \"glass\"] [root [t node-face 170.0 0.0 0.0] \"face\"] [root [t node-lenses 170.0 0.0 0.0] \"lens\"]"
  echo "[root [t $SL 210.0 0.0 0.0] \"shutter\"] [root [t $SR 210.0 0.0 0.0] \"shutter\"]"
} > "$tmp/exploded.loon"
for n in hero exploded; do (cd "$tmp" && "$V" export "$n.loon" "$n.vcad" >/dev/null); done
"$R" "$tmp/hero.vcad" --photoreal --azimuth=28 --elevation=9 --size 1600 --fill 0.72 --auto-aspect -o desk/renders/skul-hero.png >/dev/null
"$R" "$tmp/exploded.vcad" --photoreal --azimuth=40 --elevation=18 --size 1600 --fill 0.85 --auto-aspect -o desk/renders/skul-exploded.png >/dev/null
echo done
