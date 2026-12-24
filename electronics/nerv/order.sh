#!/bin/bash
# nerv: order files out of the board KiCad 10.0.9 has checked and refilled. Never from vcad. Orders nothing.
#   order.sh DRC_OUT OUT    DRC_OUT is the folder drc.sh wrote
set -euo pipefail
cd "$(dirname "$0")"
in=$(realpath "$1")/real; mkdir -p "$2"; out=$(realpath "$2")
# drc.sh writes this only after a clean check, and only for exactly these files
[ "$(cat nerv.kicad_pcb nerv.kicad_pro nerv.kicad_dru | sha256sum)" = "$(cat "$in/../checked.sha256" 2>/dev/null)" ] || { echo "FAILED: no clean DRC of the board in the repo in $1"; exit 1; }
mkdir -p "$out/gerbers"; cp "$in/nerv.kicad_pcb" "$out/nerv.kicad_pcb"
docker run --rm -u "$(id -u)" -e HOME=/tmp -v "$out:/w" kicad/kicad:10.0.9 sh -ec '
  cd /w
  kicad-cli pcb export gerbers --subtract-soldermask -l F.Cu,In1.Cu,In2.Cu,In3.Cu,In4.Cu,In5.Cu,In6.Cu,B.Cu,F.Paste,B.Paste,F.SilkS,B.SilkS,F.Mask,B.Mask,Edge.Cuts -o gerbers/ nerv.kicad_pcb
  kicad-cli pcb export drill --drill-origin absolute --excellon-separate-th -o gerbers/ nerv.kicad_pcb
  kicad-cli pcb export pos --format csv --units mm --side both -o pos.csv nerv.kicad_pcb' > "$out/log.txt" 2>&1 || { tail "$out/log.txt"; exit 1; }
node silk.ts "$out/nerv.kicad_pcb"
node order.ts "$out/nerv.kicad_pcb" "$out/pos.csv" "$out"
[ "$(ls "$out/gerbers" | wc -l)" = 18 ] || { echo "FAILED: 18 files expected in gerbers/"; exit 1; }
rm -f "$out/nerv_gerbers.zip"; (cd "$out/gerbers" && zip -q -X "$out/nerv_gerbers.zip" ./*)
cp "$in/../checked.sha256" "$out/"
echo "ok: $out"
