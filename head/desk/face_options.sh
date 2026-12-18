#!/bin/sh
# The five face options behind the wrapped smoked mask, on the desk puck (massing only):
#  o1 4in panel (pip's face)  o2 LED dot matrix  o3 two round eye displays  o4 RGB light strip  o5 no face (lenses only)
# Eyes sit on the camera baseline y +-28, z 86. -> desk/renders/face-options.png (+ face-o1..o5.png)
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}
F=$(cd fab/node && pwd); tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; mkdir -p desk/renders
"${PYTHON:-python3}" desk/split_mask.py "$tmp" >/dev/null
USE='[use node [node-puck on-desk rr-segs]]'
MAT='[material "satin_black" 0.035 0.037 0.042 0.05 0.6] [material "smoke" 0.012 0.013 0.016 0.3 0.03]
[material "face" 0.72 0.95 0.76 0.0 0.5] [material "lens" 0.035 0.04 0.045 0.3 0.08] [material "puck" 0.62 0.6 0.56 0.0 0.65]
[material "screen" 0.05 0.06 0.07 0.2 0.2] [material "ring" 0.3 0.31 0.33 0.8 0.3]'
H='[let xc [fn [s x y z] [translate x y z [rotate 0.0 90.0 0.0 s]]]]
[let plate [fn [x t cz a b r] [extrude t 0.0 0.0 [sketch x 0.0 cz 0.0 1.0 0.0 0.0 0.0 1.0 [rr-segs 0.0 0.0 a b r]]]]]
[let disc [fn [r y z x] [xc [cylinder r 0.2] x y z]]]
[let bx [fn [x0 y0 z0 x1 y1 z1] [translate x0 y0 z0 [cube [- x1 x0] [- y1 y0] [- z1 z0]]]]]'
BASE="[root [on-desk [import-mesh \"$tmp/shell-rest.stl\" :units \"mm\"]] \"satin_black\"] [root [on-desk [import-mesh \"$tmp/shell-mask.stl\" :units \"mm\"]] \"smoke\"]
[root [on-desk [plate 55.8 1.2 72.0 49.5 61.5 14.0]] \"smoke\"] [root node-puck \"puck\"]"
EZ=86.0
o1="[root [on-desk [union [disc 8.0 28.0 $EZ 57.05] [union [disc 8.0 -28.0 $EZ 57.05] [bx 57.0 -7.0 66.0 57.2 7.0 68.4]]]] \"face\"]"
# o2: round-ish eye blobs on a 3.2 mm pitch dot grid (5x5 minus corners) + a 4-dot mouth
o2=$(awk -v EZ=$EZ 'BEGIN{s="";for(e=-1;e<=1;e+=2)for(i=-2;i<=2;i++)for(j=-2;j<=2;j++){if((i*i+j*j)>5)continue;s=s sprintf(" [disc 1.0 %.1f %.1f 57.05]",e*28+i*3.2,EZ+j*3.2)}
 for(i=-1.5;i<=1.5;i++)s=s sprintf(" [disc 1.0 %.1f %.1f 57.05]",i*3.2,EZ-20);printf "[root [on-desk [union%s]] \"face\"]",s}' | sed 's/\[union \(.*\)\]\] "face"\]/[union \1]] "face"]/')
o2=$(echo "$o2" | awk '{n=gsub(/\[disc/,"&");} {print}')
o3="[root [on-desk [union [disc 15.0 28.0 $EZ 57.02] [disc 15.0 -28.0 $EZ 57.02]]] \"screen\"]
[root [on-desk [union [disc 8.0 26.0 $EZ 57.06] [disc 8.0 -30.0 $EZ 57.06]]] \"face\"]
[root [on-desk [union [disc 3.5 26.0 $EZ 57.1] [disc 3.5 -30.0 $EZ 57.1]]] \"lens\"]"
o4="[root [on-desk [bx 57.0 -40.0 $(echo "$EZ - 1.2" | bc) 57.2 40.0 $(echo "$EZ + 1.2" | bc)]] \"face\"]"
o5="[root [on-desk [union [disc 6.5 28.0 $EZ 57.02] [disc 6.5 -28.0 $EZ 57.02]]] \"ring\"]
[root [on-desk [union [disc 4.6 28.0 $EZ 57.06] [disc 4.6 -28.0 $EZ 57.06]]] \"lens\"]"
for c in o1 o2 o3 o4 o5; do
  eval "body=\$$c"
  # nested union of many discs: fold into binary unions
  body=$(echo "$body" | "${PYTHON:-python3}" -c '
import sys,re
s=sys.stdin.read()
def fold(m):
    items=re.findall(r"\[disc [^\]]*\]",m.group(1))
    out=items[-1]
    for it in reversed(items[:-1]): out=f"[union {it} {out}]"
    return out
print(re.sub(r"\[union((?: \[disc [^\]]*\]){3,})\]",fold,s))')
  { echo "$USE"; echo "$MAT"; echo "$H"; echo "$BASE"; echo "$body"; } > "$tmp/$c.loon"
  (cd "$tmp" && "$V" export "$c.loon" "$c.vcad" >/dev/null)
  "$R" "$tmp/$c.vcad" --photoreal --azimuth=20 --elevation=6 --size 900 --fill 0.8 --auto-aspect -o "desk/renders/face-$c.png" >/dev/null
done
magick desk/renders/face-o[1-5].png -resize x800 -gravity south -background white -splice 0x60 \
  -pointsize 34 -annotate +0+10 '%[base]' +append desk/renders/face-options.png
echo done
