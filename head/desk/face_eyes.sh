#!/bin/sh
# Screenless faces (Cam: NEO face, cute like K1, "it's all in the eyes", eyes up): a smooth face with the cameras behind
# two glossy dark eye domes (honest gaze). Window filled, no glass sheet.
#  e1 NEO: medium domes, eyes high, matte face
#  e2 K1-cute: big domes, a touch wider, a catch-light ring
#  e3 biomimetic: domes set in shallow orbits under a soft brow ridge
# -> desk/renders/face-eyes.png (+ face-e1..e3.png)
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}
F=$(cd fab/node && pwd); tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; mkdir -p desk/renders
USE='[use node [node-puck on-desk rr-segs fz]]'
MAT='[material "satin_black" 0.035 0.037 0.042 0.05 0.6] [material "eye" 0.004 0.004 0.005 0.15 0.03]
[material "puck" 0.62 0.6 0.56 0.0 0.65] [material "glow" 0.72 0.95 0.76 0.0 0.5] [material "socket" 0.012 0.013 0.015 0.0 0.85] [material "lens" 0.02 0.022 0.03 0.6 0.1]'
H='[let fill [extrude 2.0 0.0 0.0 [sketch 54.0 0.0 fz 0.0 1.0 0.0 0.0 0.0 1.0 [rr-segs 0.0 0.0 42.5 42.5 1.5]]]]
[let dome [fn [r h y z] [intersection [translate [- [+ 56.0 h] r] y z [sphere r]] [translate 56.0 [- y 50.0] [- z 50.0] [cube 30.0 100.0 100.0]]]]]
[let pair [fn [r h s z] [union [dome r h s z] [dome r h [- 0.0 s] z]]]]
[let xc [fn [s x y z] [translate x y z [rotate 0.0 90.0 0.0 s]]]]
[let ring [fn [ro ri y z x] [difference [xc [cylinder ro 0.4] x y z] [xc [cylinder ri 2.0] [- x 1.0] y z]]]]
[let orbit [fn [r y z] [intersection [translate [+ 56.0 [* r 0.75]] y z [sphere r]] [translate 52.0 [- y 40.0] [- z 40.0] [cube 4.0 80.0 80.0]]]]]'
SHELL="[root [on-desk [import-mesh \"$F/node-rear.stl\" :units \"mm\"]] \"satin_black\"] [root [on-desk [import-mesh \"$F/node-face.stl\" :units \"mm\"]] \"satin_black\"] [root node-puck \"puck\"]"
e1='[root [on-desk fill] "satin_black"] [root [on-desk [pair 14.0 3.5 24.0 102.0]] "eye"]'
e2='[root [on-desk fill] "satin_black"] [root [on-desk [pair 19.0 4.5 27.0 98.0]] "eye"]
[root [on-desk [translate 4.3 0.0 0.0 [union [ring 4.0 2.6 31.0 104.0 56.0] [ring 4.0 2.6 -23.0 104.0 56.0]]]] "glow"]'
e3='[root [on-desk fill] "satin_black"]
[root [on-desk [union [xc [cylinder 17.5 0.5] 56.0 24.0 104.0] [xc [cylinder 17.5 0.5] 56.0 -24.0 104.0]]] "socket"]
[root [on-desk [pair 13.0 3.5 24.0 104.0]] "eye"]
[root [on-desk [translate 56.0 -44.0 121.0 [cube 2.5 88.0 3.5]]] "satin_black"]'
for c in e1 e2 e3; do
  eval "body=\$$c"
  { echo "$USE"; echo "$MAT"; echo "$H"; echo "$SHELL"; echo "$body"; } > "$tmp/$c.loon"
  (cd "$tmp" && "$V" export "$c.loon" "$c.vcad" >/dev/null)
  "$R" "$tmp/$c.vcad" --photoreal --azimuth=20 --elevation=6 --size 900 --fill 0.8 --auto-aspect -o "desk/renders/face-$c.png" >/dev/null
done
i=0; for l in "1 · NEO" "2 · K1-cute" "3 · orbits + brow"; do
  i=$((i+1)); magick desk/renders/face-e$i.png -resize x800 -background white -gravity south -splice 0x70 -pointsize 40 -annotate +0+14 "$l" "$tmp/l$i.png"; done
magick "$tmp"/l[1-3].png +append desk/renders/face-eyes.png
echo done
