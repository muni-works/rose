#!/bin/sh
# Glassless faces (no cover glass): blends of option 1 (panel), 3 (round eye screens), 5 (lenses as eyes) on the v1.21 skull.
#  g1 bare panel: the 4in panel's own glass flush in the face (v1.21), cameras as two lenses in the brow strip
#  g2 eye screens in sockets: two 1.43in round AMOLED modules (own glass) under a brow ridge, a camera just above each
#  g3 camera eyes: the lenses are the eyes, in sockets, each ringed by a light-pipe ring that shapes expression
#  g4 eye screens + camera pupils: round eye screens around a centre bore, the camera looks out through the pupil
# -> desk/renders/face-noglass.png (+ face-g1..g4.png)
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}
F=$(cd fab/node && pwd); tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; mkdir -p desk/renders
USE='[use node [node-glass node-face node-puck on-desk rr-segs fz]]'
MAT='[material "satin_black" 0.035 0.037 0.042 0.05 0.6] [material "glass" 0.01 0.012 0.014 0.4 0.04]
[material "face" 0.72 0.95 0.76 0.0 0.5] [material "lens" 0.035 0.04 0.045 0.3 0.08] [material "puck" 0.62 0.6 0.56 0.0 0.65]
[material "screen" 0.02 0.022 0.026 0.3 0.05] [material "ring" 0.3 0.31 0.33 0.8 0.3] [material "pupil" 0.005 0.005 0.006 0.0 0.3]'
H='[let xc [fn [s x y z] [translate x y z [rotate 0.0 90.0 0.0 s]]]]
[let disc [fn [r t y z x] [xc [cylinder r t] [+ x 1.0] y z]]]
[let annulus [fn [ro ri t y z x] [difference [disc ro t y z x] [disc ri [+ t 1.0] y z [- x 0.5]]]]]
[let bx [fn [x0 y0 z0 x1 y1 z1] [translate x0 y0 z0 [cube [- x1 x0] [- y1 y0] [- z1 z0]]]]]
[let fill [extrude 2.0 0.0 0.0 [sketch 54.0 0.0 fz 0.0 1.0 0.0 0.0 0.0 1.0 [rr-segs 0.0 0.0 42.5 42.5 1.5]]]]'
SHELL="[root [on-desk [import-mesh \"$F/node-rear.stl\" :units \"mm\"]] \"satin_black\"] [root [on-desk [import-mesh \"$F/node-face.stl\" :units \"mm\"]] \"satin_black\"] [root node-puck \"puck\"]"
BROW='[root [on-desk [bx 56.0 -46.0 108.0 59.0 46.0 112.0]] "satin_black"]'
g1='[root [on-desk node-glass] "glass"] [root [on-desk node-face] "face"]
[root [on-desk [union [disc 5.2 0.2 28.0 130.0 55.9] [disc 5.2 0.2 -28.0 130.0 55.9]]] "ring"]
[root [on-desk [union [disc 4.0 0.4 28.0 130.0 56.1] [disc 4.0 0.4 -28.0 130.0 56.1]]] "lens"]'
g2="[root [on-desk fill] \"satin_black\"] $BROW
[root [on-desk [union [disc 19.0 0.3 28.0 88.0 55.0] [disc 19.0 0.3 -28.0 88.0 55.0]]] \"ring\"]
[root [on-desk [union [disc 17.0 0.7 28.0 88.0 55.3] [disc 17.0 0.7 -28.0 88.0 55.3]]] \"screen\"]
[root [on-desk [union [disc 8.5 0.2 26.5 88.0 56.0] [disc 8.5 0.2 -29.5 88.0 56.0]]] \"face\"]
[root [on-desk [union [disc 3.6 0.2 26.5 88.0 56.2] [disc 3.6 0.2 -29.5 88.0 56.2]]] \"pupil\"]
[root [on-desk [union [disc 2.6 0.4 28.0 116.0 58.8] [disc 2.6 0.4 -28.0 116.0 58.8]]] \"lens\"]"
g3="[root [on-desk fill] \"satin_black\"] $BROW
[root [on-desk [union [disc 13.0 0.4 28.0 88.0 55.0] [disc 13.0 0.4 -28.0 88.0 55.0]]] \"face\"]
[root [on-desk [union [disc 10.5 0.6 28.0 88.0 55.4] [disc 10.5 0.6 -28.0 88.0 55.4]]] \"screen\"]
[root [on-desk [union [disc 7.2 0.3 28.0 88.0 56.0] [disc 7.2 0.3 -28.0 88.0 56.0]]] \"ring\"]
[root [on-desk [union [disc 6.0 0.4 28.0 88.0 56.3] [disc 6.0 0.4 -28.0 88.0 56.3]]] \"lens\"]"
g4="[root [on-desk fill] \"satin_black\"] $BROW
[root [on-desk [union [disc 19.0 0.3 28.0 88.0 55.0] [disc 19.0 0.3 -28.0 88.0 55.0]]] \"ring\"]
[root [on-desk [union [disc 17.0 0.7 28.0 88.0 55.3] [disc 17.0 0.7 -28.0 88.0 55.3]]] \"screen\"]
[root [on-desk [union [disc 10.0 0.2 28.0 88.0 56.0] [disc 10.0 0.2 -28.0 88.0 56.0]]] \"face\"]
[root [on-desk [union [disc 4.6 0.4 28.0 88.0 56.2] [disc 4.6 0.4 -28.0 88.0 56.2]]] \"lens\"]"
for c in g1 g2 g3 g4; do
  eval "body=\$$c"
  { echo "$USE"; echo "$MAT"; echo "$H"; echo "$SHELL"; echo "$body"; } > "$tmp/$c.loon"
  (cd "$tmp" && "$V" export "$c.loon" "$c.vcad" >/dev/null)
  "$R" "$tmp/$c.vcad" --photoreal --azimuth=20 --elevation=6 --size 900 --fill 0.8 --auto-aspect -o "desk/renders/face-$c.png" >/dev/null
done
i=0; for l in "A · bare panel, brow cams" "B · eye screens + brow cams" "C · camera eyes + light rings" "D · eye screens, camera pupils"; do
  i=$((i+1)); magick desk/renders/face-g$i.png -resize x800 -background white -gravity south -splice 0x70 -pointsize 38 -annotate +0+14 "$l" "$tmp/l$i.png"; done
magick "$tmp"/l[1-4].png +append desk/renders/face-noglass.png
echo done
