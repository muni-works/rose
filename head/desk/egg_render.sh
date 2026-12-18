#!/bin/sh
# skul v2 egg: desk 3/4, front, exploded (face plate off, eye cams, nogn + pack blocks), on the mini.
# -> desk/renders/egg-{desk,front,exploded,mini}.png. Needs VCAD, VCAD_RENDER, PYTHON (manifold3d).
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}; B=${MINI:-$HOME/Developer/rose/body/vcad/mini}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; cp -R "$B/stl" "$tmp/"; mkdir -p desk/renders
"$PY" desk/egg.py "$tmp" >/dev/null
MAT='[material "shell" 0.035 0.037 0.042 0.05 0.6] [material "puck" 0.62 0.6 0.56 0.0 0.65]
[material "bezel" 0.08 0.085 0.09 0.7 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02]
[material "pcb" 0.05 0.25 0.12 0.0 0.5] [material "cell" 0.2 0.35 0.6 0.3 0.4] [material "alu" 0.75 0.75 0.77 1.0 0.3]'
I() { echo "[import-mesh \"$tmp/$1.stl\" :units \"mm\"]"; }
HEAD="[root [on-desk $(I egg-crown)] \"shell\"] [root [on-desk $(I egg-face)] \"shell\"] [root [on-desk $(I egg-bezels)] \"bezel\"] [root [on-desk $(I egg-lenses)] \"lens\"]"
{ echo '[use node [node-puck on-desk]]'; echo "$MAT"; echo "$HEAD [root node-puck \"puck\"]"; } > "$tmp/d.loon"
{ echo '[use node [node-puck]]'; echo "$MAT"
  echo "[root $(I egg-crown) \"shell\"]"
  echo "[root [translate 90.0 0.0 0.0 $(I egg-face)] \"shell\"] [root [translate 90.0 0.0 0.0 $(I egg-bezels)] \"bezel\"] [root [translate 90.0 0.0 0.0 $(I egg-lenses)] \"lens\"]"
  echo "[root [translate 45.0 0.0 0.0 $(I egg-cams)] \"pcb\"] [root [translate 60.0 0.0 0.0 $(I egg-lids)] \"alu\"]"
  echo "[root [translate -52.0 -15.0 46.0 [cube 85.0 2.0 56.0]] \"pcb\"] [root [translate -45.0 -13.0 51.5 [cube 70.0 30.0 45.0]] \"alu\"]"
  echo "[root [translate -42.0 -135.0 42.0 [cube 72.0 26.0 66.0]] \"cell\"]"
  echo "[root [translate 4.0 0.0 -40.0 [cylinder 29.3 6.0]] \"alu\"]"; } > "$tmp/x.loon"
STRIP='cortex-\|dock-face\|dock-pogo\|dock-cones\|dock-magnets\|dock-pawl\|dock-release\|head-dock\|head-H1\|cover-dockcollar\|\[use cortex'
{ grep -v "$STRIP" "$B/mini.loon" | sed '/^\[assembly/,$d'; echo "$MAT"
  grep -v "$STRIP" "$B/mini.loon" | sed -n '/^\[assembly/,$p' | awk -v H="$(I egg-solid)" -v Bz="$(I egg-bezels)" -v L="$(I egg-lenses)" '
    {print}
    /\[part "node-foot_rl"/ && !p {p=1
      print "   [part \"skul-head\" [translate 0.0 0.0 30.0 " H "] \"shell\"]"
      print "   [part \"skul-bez\" [translate 0.0 0.0 30.0 " Bz "] \"bezel\"]"
      print "   [part \"skul-lens\" [translate 0.0 0.0 30.0 " L "] \"lens\"]"
      print "   [part \"skul-chuk\" [translate 4.0 0.0 6.0 [cylinder 30.0 24.0]] \"shell\"]"}
    /\[instance "rs00-headpitch_i"/ && !q {q=1; split("head bez lens chuk",n," "); for(i=1;i<=4;i++) print "   [instance \"skul-" n[i] "_i\" \"skul-" n[i] "\" 0.0 0.0 0.000]"}
    /\[fixed-joint "fix_cable-hspine"/ && !r {r=1; split("head bez lens chuk",n," "); for(i=1;i<=4;i++) print "   [fixed-joint \"fix_skul-" n[i] "\" \"cover-headcheek_i\" 0.0 0.0 0.0 \"skul-" n[i] "_i\" 0.0 0.0 0.0]"}'
} > "$tmp/m.loon"
(cd "$tmp" && for f in d x m; do "$V" export $f.loon $f.vcad >/dev/null; done)
"$R" "$tmp/d.vcad" --photoreal --azimuth=28 --elevation=8 --size 1200 --fill 0.78 --auto-aspect -o desk/renders/egg-desk.png >/dev/null
"$R" "$tmp/d.vcad" --photoreal --azimuth=0 --elevation=3 --size 1200 --fill 0.78 --auto-aspect -o desk/renders/egg-front.png >/dev/null
"$R" "$tmp/x.vcad" --photoreal --azimuth=35 --elevation=18 --size 1400 --fill 0.85 --auto-aspect -o desk/renders/egg-exploded.png >/dev/null
"$R" "$tmp/m.vcad" --photoreal --azimuth=30 --elevation=8 --size 1400 --fill 0.85 --auto-aspect -o desk/renders/egg-mini.png >/dev/null
echo done
