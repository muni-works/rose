#!/bin/sh
# skul concept 1 (smoked mask, eyes at the camera positions, 63 mm apart) on the rose mini body, in place of cortex.
# Body: ~/Developer/rose/body/vcad/mini/mini.loon (generated; copied, cortex-* stripped, skul parts fixed to the head link).
# -> desk/renders/skul-mini-34.png, skul-mini-front.png. Needs VCAD, VCAD_RENDER.
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; B=${MINI:-$HOME/Developer/rose/body/vcad/mini}
F=$(cd fab/node && pwd); tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp -R "$B/stl" "$tmp/"; cp node.loon "$tmp/"
Z=50.7   # cortex frame origin above the head link, same seat
EY=31.5  # eyes = camera lenses, 63 mm baseline
{
  grep -v 'cortex-\|dock-face\|dock-pogo\|dock-cones\|dock-magnets\|dock-pawl\|dock-release\|\[use cortex' "$B/mini.loon" | sed '/^\[assembly/,$d'
  echo '[material "smoke" 0.012 0.013 0.016 0.3 0.03] [material "face" 0.72 0.95 0.76 0.0 0.5]'
  echo '[use node [rr-segs fz]]'
  echo "[let plate [fn [x t cz a b r] [extrude t 0.0 0.0 [sketch x 0.0 cz 0.0 1.0 0.0 0.0 0.0 1.0 [rr-segs 0.0 0.0 a b r]]]]]"
  echo "[let eye [fn [s] [translate 57.25 [* s $EY] 92.0 [rotate 0.0 90.0 0.0 [cylinder 8.0 0.2]]]]]"
  grep -v 'cortex-\|dock-face\|dock-pogo\|dock-cones\|dock-magnets\|dock-pawl\|dock-release\|\[use cortex' "$B/mini.loon" | sed -n '/^\[assembly/,$p' | awk -v F="$F" -v Z="$Z" '
    /^\[assembly/ {print; getline; print; next} {print}
    /\[part "node-foot_rl"/ && !p {p=1
      print "   [part \"skul-rear\" [translate 0.0 0.0 " Z " [import-mesh \"" F "/node-rear.stl\" :units \"mm\"]] \"satin_black\"]"
      print "   [part \"skul-face\" [translate 0.0 0.0 " Z " [import-mesh \"" F "/node-face.stl\" :units \"mm\"]] \"satin_black\"]"
      print "   [part \"skul-mask\" [translate 0.0 0.0 " Z " [plate 56.0 1.2 72.0 49.0 61.0 14.0]] \"smoke\"]"
      print "   [part \"skul-eyes\" [translate 0.0 0.0 " Z " [union [eye 1.0] [eye -1.0]]] \"face\"]"}
    /\[instance "head-dock_i"/ && !q {q=1; for (i=0;i<4;i++){n=(i==0?"rear":i==1?"face":i==2?"mask":"eyes"); print "   [instance \"skul-" n "_i\" \"skul-" n "\" 0.0 0.0 0.000]"}}
    /\[fixed-joint "fix_head-dock"/ && !r {r=1; for (i=0;i<4;i++){n=(i==0?"rear":i==1?"face":i==2?"mask":"eyes"); print "   [fixed-joint \"fix_skul-" n "\" \"cover-headcheek_i\" 0.0 0.0 0.0 \"skul-" n "_i\" 0.0 0.0 0.0]"}}'
} > "$tmp/mini.loon"
(cd "$tmp" && "$V" export mini.loon mini.vcad >/dev/null)
"$R" "$tmp/mini.vcad" --photoreal --azimuth=34 --elevation=10 --size 1400 --fill 0.8 --auto-aspect -o desk/renders/skul-mini-34.png >/dev/null
"$R" "$tmp/mini.vcad" --photoreal --azimuth=0 --elevation=4 --size 1400 --fill 0.8 --auto-aspect -o desk/renders/skul-mini-front.png >/dev/null
echo done
