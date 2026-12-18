#!/bin/sh
# skul + tilt module on the rose mini and full bodies, to judge proportion (2026-12-18). rose's head stack (cortex,
# dock, head-yaw/pitch actuators, neck sleeve/ring/pucks) is stripped; the tilt module's pitch axis lands on rose's
# old head-pitch axis (mini z 59.2, full z 68.35 in the head frame). -> desk/renders/skul-rose.png
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}; BB=${ROSE:-$HOME/Developer/rose/body/vcad}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
"$PY" desk/egg.py "$tmp" >/dev/null; "$PY" desk/egg_lymb.py "$tmp" >/dev/null; "$PY" desk/tilt_module.py "$tmp" >/dev/null
# full gets the egg at 110 % (about the egg's foot centre, x 4), so skul reads in proportion on the larger body
"$PY" -c "
import trimesh,sys
for n in ('egg-crown','egg-face','egg-bezels','egg-lenses'):
    m=trimesh.load('$tmp/'+n+'.stl'); m.apply_translation([-4,0,0]); m.apply_scale(1.1); m.apply_translation([4,0,0]); m.export('$tmp/'+n+'-110.stl')"
I() { echo "[import-mesh \"$tmp/$1.stl\" :units \"mm\"]"; }
MAT='[material "skul" 0.07 0.07 0.075 0.0 0.55] [material "orange" 1.0 0.26 0.0 0.0 0.45]
[material "anod" 0.06 0.06 0.065 0.9 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02]'
STRIP='cortex-\|dock-face\|dock-pogo\|dock-cones\|dock-magnets\|dock-pawl\|dock-release\|head-dock\|head-H1\|cover-dockcollar\|\[use cortex\|-headyaw\|-headpitch\|cover-necksleeve\|trim-neckring\|trim-neckpuck\|cover-headhub\|neck-N0\|neck-N1\|trim-neckbase'
PZ=41.5; SZ=73.0; RZ=64.0
for body in mini full; do
  case $body in mini) BP=59.2; E="";; full) BP=68.35; E="-110";; esac
  D=$(echo "$BP - $PZ - ${DROP:-20}" | bc)   # sit the bottom chuk where rose's neck base was
  cp -R "$BB/$body/stl" "$tmp/" 2>/dev/null || true
  PARTS="tm-chuk-bot:anod:0 tm-base:skul:0 tm-caps:anod:0 tm-yoke:skul:0 tm-chuk-top:anod:0 el-ring:orange:$RZ egg-crown$E:skul:$SZ egg-face$E:skul:$SZ egg-bezels$E:anod:$SZ egg-lenses$E:lens:$SZ"
  { grep -v "$STRIP" "$BB/$body/$body.loon" | sed '/^\[assembly/,$d'; echo "$MAT"
    grep -v "$STRIP" "$BB/$body/$body.loon" | sed -n '/^\[assembly/,$p' > "$tmp/asm"
    awk -v P="$PARTS" -v D="$D" -v T="$tmp" '
      BEGIN{n=split(P,a," ")}
      {print}
      /^ *\[part "/ && !p {p=1; for(i=1;i<=n;i++){split(a[i],q,":"); dx=(q[1] ~ /^egg-/)?-4.0:0.0
        print "   [part \"sk-" q[1] "\" [translate " dx " 0.0 " D+q[3] " [import-mesh \"" T "/" q[1] ".stl\" :units \"mm\"]] \"" q[2] "\"]"}}
      /^ *\[instance "/ && !r {r=1; for(i=1;i<=n;i++){split(a[i],q,":"); print "   [instance \"sk-" q[1] "_i\" \"sk-" q[1] "\" 0.0 0.0 0.000]"}}
      /^ *\[fixed-joint "/ && !t {t=1; for(i=1;i<=n;i++){split(a[i],q,":"); print "   [fixed-joint \"fix_sk-" q[1] "\" \"cover-headcheek_i\" 0.0 0.0 0.0 \"sk-" q[1] "_i\" 0.0 0.0 0.0]"}}' "$tmp/asm"
  } > "$tmp/$body.loon"
  (cd "$tmp" && "$V" export $body.loon $body.vcad >/dev/null)
  "$R" "$tmp/$body.vcad" --photoreal --azimuth=30 --elevation=8 --size 1400 --fill 0.88 --auto-aspect -o "$tmp/$body.png" >/dev/null
  "$R" "$tmp/$body.vcad" --photoreal --azimuth=90 --elevation=2 --size 1400 --fill 0.88 --auto-aspect -o "$tmp/${body}s.png" >/dev/null
done
magick "$tmp/mini.png" "$tmp/minis.png" "$tmp/full.png" "$tmp/fulls.png" -resize x1100 -background white +append desk/renders/skul-rose.png; echo done
