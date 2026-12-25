#!/bin/bash
# ring.mjs -> ring.loon -> KiCad board, rule check, and a picture of each side. Nothing in the repo is changed.
#   VCAD       vcad program
#   KICAD_LIB  folder with symbols/ and footprints/ out of the kicad/kicad:10.0.9 image
#   OUT        where the files go (default: a new temporary folder)
set -euo pipefail
cd "$(dirname "$0")"; here=$PWD
VCAD=${VCAD:-vcad}; : "${KICAD_LIB:?folder with the KiCad 10.0.9 symbols/ and footprints/}"
OUT=${OUT:-$(mktemp -d)}; mkdir -p "$OUT/fp" "$OUT/again/ring.pretty"
ln -sfn "$here/ring.pretty" "$OUT/fp/skul.pretty"
export VCAD_KICAD_SYMBOLS=$KICAD_LIB/symbols VCAD_KICAD_FOOTPRINTS=$OUT/fp
node ring.mjs "$OUT/again" >/dev/null
cmp ring.loon "$OUT/again/ring.loon"; cmp ring.pretty/RING.kicad_mod "$OUT/again/ring.pretty/RING.kicad_mod"; echo "files are what ring.mjs writes"
"$VCAD" export ring.loon "$OUT/ring.kicad_pcb" --no-cache > "$OUT/export.txt" 2>&1 || { tail -n 20 "$OUT/export.txt"; exit 1; }
k() { docker run --rm --memory 4g --cpus 2 -u "$(id -u)" -e HOME=/tmp -v "$OUT:/w" kicad/kicad:10.0.9 kicad-cli "$@" > /dev/null; }
k pcb drc --severity-all --all-track-errors --format json -o /w/drc.json /w/ring.kicad_pcb & a=$!
k pcb export svg --mode-single --page-size-mode 2 --exclude-drawing-sheet -l F.Cu,F.Mask,Edge.Cuts -o /w/gold-side.svg /w/ring.kicad_pcb & b=$!
k pcb export svg --mode-single --page-size-mode 2 --exclude-drawing-sheet -l B.Cu,B.Mask,Edge.Cuts -o /w/wire-side.svg /w/ring.kicad_pcb & c=$!
wait $a; wait $b; wait $c
node drc.mjs "$OUT/drc.json"; echo "$OUT"
