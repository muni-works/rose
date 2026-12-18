#!/bin/sh
# skul v2 face mock (NEO / K1 direction): no screen or glass, two recessed camera-lens eyes, chin windows plugged.
# Desk 3/4 + front, and on the rose mini. -> desk/renders/skul-v2-face-*.png. Needs VCAD, VCAD_RENDER, PYTHON (manifold3d).
set -e
R=${VCAD_RENDER:?}; V=${VCAD:?}; PY=${PYTHON:-python3}
F=$(cd fab/node && pwd); tmp=$(cd "$(mktemp -d .renderXXXX)" && pwd); trap 'rm -rf "$tmp"' EXIT
cp node.loon "$tmp/"; mkdir -p desk/renders
"$PY" desk/face_v2.py "$tmp" ${EY:-25.0} ${EZ:-90.0} >/dev/null
I() { echo "[import-mesh \"$1\" :units \"mm\"]"; }
{ echo '[use node [node-puck on-desk]]'
  echo '[material "satin_black" 0.035 0.037 0.042 0.05 0.6] [material "puck" 0.62 0.6 0.56 0.0 0.65]
[material "bezel" 0.08 0.085 0.09 0.7 0.35] [material "lens" 0.01 0.012 0.02 0.2 0.02]'
  echo "[root [on-desk $(I "$F/node-rear.stl")] \"satin_black\"] [root [on-desk $(I "$tmp/face-v2.stl")] \"satin_black\"] [root node-puck \"puck\"]"
  echo "[root [on-desk $(I "$tmp/eye-bezels.stl")] \"bezel\"] [root [on-desk $(I "$tmp/eye-lenses.stl")] \"lens\"]"
} > "$tmp/d.loon"
(cd "$tmp" && "$V" export d.loon d.vcad >/dev/null)
"$R" "$tmp/d.vcad" --photoreal --azimuth=24 --elevation=6 --size 1200 --fill 0.78 --auto-aspect -o desk/renders/skul-v2-face-desk.png >/dev/null
"$R" "$tmp/d.vcad" --photoreal --azimuth=0 --elevation=3 --size 1200 --fill 0.78 --auto-aspect -o desk/renders/skul-v2-face-front.png >/dev/null
echo done
