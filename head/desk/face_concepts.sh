#!/bin/sh
# Face concepts on the v1.21 skull, side by side (concept massing only, nothing fitted):
#  1 smoked mask: one tinted glass brow-to-chin over the 4in square panel, pip's eyes floating in it
#  3 sockets + lids: two round eye displays under domed lenses, printed lids = privacy shutters, cameras at the bridge
#  4 brow visor: a bar display in a slot at eye height, sculpted lower face
# -> desk/renders/face-concepts.png (+ face-c1/c3/c4.png). Needs VCAD, VCAD_RENDER.
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}
F=$(cd fab/node && pwd); tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; mkdir -p desk/renders
USE='[use node [node-face node-puck on-desk bx rr-segs fz]]'
MAT='[material "satin_black" 0.035 0.037 0.042 0.05 0.6] [material "smoke" 0.012 0.013 0.016 0.3 0.03]
[material "face" 0.72 0.95 0.76 0.0 0.5] [material "lens" 0.035 0.04 0.045 0.3 0.08] [material "puck" 0.62 0.6 0.56 0.0 0.65]
[material "lid" 0.05 0.052 0.058 0.1 0.45]'
H='[let xc [fn [s x y z] [translate x y z [rotate 0.0 90.0 0.0 s]]]]
[let plate [fn [x t cz a b r] [extrude t 0.0 0.0 [sketch x 0.0 cz 0.0 1.0 0.0 0.0 0.0 1.0 [rr-segs 0.0 0.0 a b r]]]]]
[let fill [plate 54.0 2.0 fz 42.5 42.5 1.5]]'
SHELL="[root [on-desk [import-mesh \"$F/node-rear.stl\" :units \"mm\"]] \"satin_black\"] [root [on-desk [import-mesh \"$F/node-face.stl\" :units \"mm\"]] \"satin_black\"] [root node-puck \"puck\"]"
c1='[root [on-desk [plate 56.0 1.2 72.0 49.0 61.0 14.0]] "smoke"]
[root [on-desk [translate 1.25 0.0 0.0 node-face]] "face"]'
eye() { echo "[root [on-desk [xc [cylinder 17.0 2.2] 56.0 $1 92.0]] \"smoke\"] [root [on-desk [xc [cylinder 8.0 0.2] 58.2 $1 92.0]] \"face\"]
[root [on-desk [intersection [xc [cylinder 18.5 1.6] 58.25 $1 92.0] [bx 58.0 -60.0 99.0 61.0 60.0 120.0]]] \"lid\"]"; }
c3="[root [on-desk fill] \"satin_black\"] $(eye 24.0) $(eye -24.0)
[root [on-desk [xc [cylinder 3.2 0.6] 56.0 0.0 84.0]] \"lens\"]
[root [on-desk [bx 56.0 -46.0 112.5 58.5 46.0 116.0]] \"satin_black\"]"
c4='[root [on-desk fill] "satin_black"]
[root [on-desk [plate 56.0 1.2 96.0 47.0 11.0 9.0]] "smoke"]
[root [on-desk [bx 57.2 9.0 93.0 57.4 27.0 99.0]] "face"] [root [on-desk [bx 57.2 -27.0 93.0 57.4 -9.0 99.0]] "face"]'
for c in c1 c3 c4; do
  eval "body=\$$c"
  { echo "$USE"; echo "$MAT"; echo "$H"; echo "$SHELL"; echo "$body"; } > "$tmp/$c.loon"
  (cd "$tmp" && "$V" export "$c.loon" "$c.vcad" >/dev/null)
  "$R" "$tmp/$c.vcad" --photoreal --azimuth=24 --elevation=8 --size 1000 --fill 0.78 --auto-aspect -o "desk/renders/face-$c.png" >/dev/null
done
magick desk/renders/face-c1.png desk/renders/face-c3.png desk/renders/face-c4.png -resize x900 +append desk/renders/face-concepts.png
echo done
