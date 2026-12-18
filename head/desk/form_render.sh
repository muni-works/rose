#!/bin/sh
# Render the skul v2 form studies (desk/form_studies.py): each head on the desk puck (3/4) and on the rose mini (3/4),
# -> desk/renders/form-{f1,f2,f3}-{desk,mini}.png and form-studies.png. Needs VCAD, VCAD_RENDER, PYTHON (manifold3d).
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}; B=${MINI:-$HOME/Developer/rose/body/vcad/mini}
tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; cp -R "$B/stl" "$tmp/"; mkdir -p desk/renders
"$PY" desk/form_studies.py "$tmp" >/dev/null
MAT='[material "shell" 0.035 0.037 0.042 0.05 0.6] [material "puck" 0.62 0.6 0.56 0.0 0.65]
[material "bezel" 0.08 0.085 0.09 0.7 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02]'
I() { echo "[import-mesh \"$tmp/$1.stl\" :units \"mm\"]"; }
STRIP='cortex-\|dock-face\|dock-pogo\|dock-cones\|dock-magnets\|dock-pawl\|dock-release\|head-dock\|head-H1\|cover-dockcollar\|\[use cortex'
for f in f1 f2 f3; do
  { echo '[use node [node-puck on-desk]]'; echo "$MAT"
    echo "[root [on-desk $(I $f-head)] \"shell\"] [root [on-desk $(I $f-bezels)] \"bezel\"] [root [on-desk $(I $f-lenses)] \"lens\"] [root node-puck \"puck\"]"
  } > "$tmp/$f-d.loon"
  { grep -v "$STRIP" "$B/mini.loon" | sed '/^\[assembly/,$d'; echo "$MAT"
    grep -v "$STRIP" "$B/mini.loon" | sed -n '/^\[assembly/,$p' | awk -v H="$(I $f-head)" -v Bz="$(I $f-bezels)" -v L="$(I $f-lenses)" '
      {print}
      /\[part "node-foot_rl"/ && !p {p=1
        print "   [part \"skul-head\" [translate 0.0 0.0 46.0 " H "] \"shell\"]"
        print "   [part \"skul-bez\" [translate 0.0 0.0 46.0 " Bz "] \"bezel\"]"
        print "   [part \"skul-lens\" [translate 0.0 0.0 46.0 " L "] \"lens\"]"
        print "   [part \"skul-chuk\" [translate 0.0 0.0 22.0 [cylinder 30.0 24.0]] \"shell\"]"}
      /\[instance "rs00-headpitch_i"/ && !q {q=1; split("head bez lens chuk",n," "); for(i=1;i<=4;i++) print "   [instance \"skul-" n[i] "_i\" \"skul-" n[i] "\" 0.0 0.0 0.000]"}
      /\[fixed-joint "fix_cable-hspine"/ && !r {r=1; split("head bez lens chuk",n," "); for(i=1;i<=4;i++) print "   [fixed-joint \"fix_skul-" n[i] "\" \"cover-headcheek_i\" 0.0 0.0 0.0 \"skul-" n[i] "_i\" 0.0 0.0 0.0]"}'
  } > "$tmp/$f-m.loon"
  (cd "$tmp" && "$V" export $f-d.loon $f-d.vcad >/dev/null && "$V" export $f-m.loon $f-m.vcad >/dev/null)
  "$R" "$tmp/$f-d.vcad" --photoreal --azimuth=24 --elevation=6 --size 1000 --fill 0.78 --auto-aspect -o desk/renders/form-$f-desk.png >/dev/null
  "$R" "$tmp/$f-m.vcad" --photoreal --azimuth=30 --elevation=8 --size 1400 --fill 0.85 --auto-aspect -o desk/renders/form-$f-mini.png >/dev/null
done
i=0; for l in "1 · egg (NEO)" "2 · pod (K1)" "3 · skull"; do i=$((i+1))
  magick desk/renders/form-f$i-desk.png -resize x700 "$tmp/d$i.png"; magick desk/renders/form-f$i-mini.png -resize x900 -gravity center -crop 700x900+0+0 +repage "$tmp/m$i.png" 2>/dev/null || magick desk/renders/form-f$i-mini.png -resize x900 "$tmp/m$i.png"
  magick "$tmp/d$i.png" "$tmp/m$i.png" -background white -gravity center -append -gravity south -splice 0x70 -pointsize 40 -annotate +0+14 "$l" "$tmp/c$i.png"; done
magick "$tmp"/c[1-3].png -background white -gravity north +append desk/renders/form-studies.png
echo done
