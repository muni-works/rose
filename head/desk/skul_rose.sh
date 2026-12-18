#!/bin/sh
# skul + tilt module on the rose mini and full bodies, to judge proportion (2026-12-18). rose's head stack (cortex,
# dock, head-yaw/pitch actuators, neck sleeve/ring/pucks) is stripped; the tilt module's pitch axis lands on rose's
# old head-pitch axis (mini z 59.2, full z 68.35 in the head frame). -> desk/renders/skul-rose.png
set -e
# ARMSRC=<rose checkout at origin/main a2ccd6d>/arm puts the latest lymb arms on (desk/lymb_arms.py)
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}; BB=${ROSE:-$HOME/Developer/rose/body/vcad}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
"$PY" desk/egg.py "$tmp" >/dev/null; "$PY" desk/egg_lymb.py "$tmp" >/dev/null
# mini: slim EduLite 05 module (Ø48 x 46 drum). full: RS00 module (Ø59 x 56) under an adult-size skul-full:
# the egg scaled per axis about its foot centre (x 4) by 1.55 / 1.2 / 1.45 -> about 174 D x 151 W x 226 H.
"$PY" -c "
import trimesh,sys
trimesh.creation.cylinder(radius=36.0,height=4.0,sections=128).apply_translation([0,0,8.0]).export('$tmp/tm-rx.stl')   # flat chest-top chuk receiver, z 6..10
for n in ('egg-crown','egg-face','egg-bezels','egg-lenses'):
    m=trimesh.load('$tmp/'+n+'.stl'); m.apply_translation([-4,0,0]); m.apply_scale([1.55,1.2,1.45]); m.apply_translation([4,0,0]); m.export('$tmp/'+n+'-adult.stl')"
for b in mini full; do mkdir -p "$tmp/$b"; cp "$tmp"/egg-*.stl "$tmp"/el-ring.stl "$tmp"/tm-rx.stl "$tmp/$b/"; done
"$PY" desk/tilt_module.py "$tmp/mini" 24 23 >/dev/null; "$PY" desk/tilt_module.py "$tmp/full" 29.5 28 >/dev/null
I() { echo "[import-mesh \"$tmp/$1.stl\" :units \"mm\"]"; }
MAT='[material "skul" 0.07 0.07 0.075 0.0 0.55] [material "orange" 1.0 0.26 0.0 0.0 0.45]
[material "anod" 0.06 0.06 0.065 0.9 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02]'
STRIP='cortex-\|dock-face\|dock-pogo\|dock-cones\|dock-magnets\|dock-pawl\|dock-release\|head-dock\|head-H1\|cover-dockcollar\|\[use cortex\|-headyaw\|-headpitch\|cover-necksleeve\|trim-neckring\|trim-neckpuck\|cover-headhub\|neck-N0\|neck-N1\|trim-neckbase\|_[lr]a[_"]'   # + rose's own arms (swapped for lymbs)
for body in mini full; do
  case $body in mini) BP=59.2; DROP=50; E=""; PZ=41.5; SZ=73.0;; full) BP=68.35; DROP=79; E="-adult"; PZ=47.0; SZ=84.0;; esac
  RZ=$(echo "$SZ - 9" | bc)
  D=$(echo "$BP - $PZ - $DROP" | bc)   # bottom chuk lands on the chest top (measured with vcad eval-json: mini 829, full 1522)
  cp -R "$BB/$body/stl" "$tmp/" 2>/dev/null || true
  PARTS="tm-rx:anod:0 tm-chuk-bot:anod:0 tm-base:skul:0 tm-caps:anod:0 tm-yoke:skul:0 tm-chuk-top:anod:0 el-ring:orange:$RZ egg-crown$E:skul:$SZ egg-face$E:skul:$SZ egg-bezels$E:anod:$SZ egg-lenses$E:lens:$SZ"
  { grep -v "$STRIP" "$BB/$body/$body.loon" | sed '/^\[assembly/,$d'; echo "$MAT"
    grep -v "$STRIP" "$BB/$body/$body.loon" | sed -n '/^\[assembly/,$p' > "$tmp/asm"
    awk -v P="$PARTS" -v D="$D" -v T="$tmp/$body" '
      BEGIN{n=split(P,a," ")}
      {print}
      /^ *\[part "/ && !p {p=1; for(i=1;i<=n;i++){split(a[i],q,":"); dx=(q[1] ~ /^egg-/)?-4.0:0.0
        print "   [part \"sk-" q[1] "\" [translate " dx " 0.0 " D+q[3] " [import-mesh \"" T "/" q[1] ".stl\" :units \"mm\"]] \"" q[2] "\"]"}}
      /^ *\[instance "/ && !r {r=1; for(i=1;i<=n;i++){split(a[i],q,":"); print "   [instance \"sk-" q[1] "_i\" \"sk-" q[1] "\" 0.0 0.0 0.000]"}}
      /^ *\[fixed-joint "/ && !t {t=1; for(i=1;i<=n;i++){split(a[i],q,":"); print "   [fixed-joint \"fix_sk-" q[1] "\" \"cover-headcheek_i\" 0.0 0.0 0.0 \"sk-" q[1] "_i\" 0.0 0.0 0.0]"}}' "$tmp/asm"
    [ -n "$ARMSRC" ] && ARMSRC="$ARMSRC" "$PY" desk/lymb_arms.py $body "$tmp/arms-$body.loon" >/dev/null && cat "$tmp/arms-$body.loon"
  } > "$tmp/$body.loon"
  (cd "$tmp" && "$V" export $body.loon $body.vcad >/dev/null)
  "$R" "$tmp/$body.vcad" --photoreal --azimuth=30 --elevation=8 --size 1400 --fill 0.88 --auto-aspect -o "$tmp/$body.png" >/dev/null
  "$R" "$tmp/$body.vcad" --photoreal --azimuth=90 --elevation=2 --size 1400 --fill 0.88 --auto-aspect -o "$tmp/${body}s.png" >/dev/null
done
cp "$tmp"/mini.loon "$tmp"/full.loon "$tmp"/*.stl ${KEEP:-/dev/null} 2>/dev/null || true
magick "$tmp/mini.png" "$tmp/minis.png" "$tmp/full.png" "$tmp/fulls.png" -resize x1100 -background white +append desk/renders/skul-rose.png; echo done
