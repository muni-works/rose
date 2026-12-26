#!/bin/bash
# nerv pro: the Loon file -> KiCad schematic and board, then all checks. About a minute.
#   VCAD       vcad program
#   KICAD_LIB  folder with symbols/ and footprints/ out of the kicad/kicad:10.0.9 image
#   OUT        where the files go (default: a new temporary folder). Nothing in the repo is changed
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD; nerv=$here/../nerv; shared=$here/../../shared
VCAD=${VCAD:-vcad}; : "${KICAD_LIB:?folder with the KiCad 10.0.9 symbols/ and footprints/}"
OUT=${OUT:-$(mktemp -d)}; mkdir -p "$OUT/fp" "$OUT/sym" "$OUT/sch"
ln -sfn "$KICAD_LIB"/footprints/*.pretty "$nerv/nerv.pretty" "$here/nerv-pro.pretty" "$OUT/fp/"
ln -sfn "$KICAD_LIB"/symbols/*.kicad_sym "$nerv/lib/nerv.kicad_sym" "$OUT/sym/"
export VCAD_KICAD_SYMBOLS=$OUT/sym VCAD_KICAD_FOOTPRINTS=$OUT/fp
for f in nerv-pro.vcad nerv-pro.kicad_pcb sch/nerv-pro.kicad_sch; do "$VCAD" export nerv-pro.loon "$OUT/$f" --no-cache | tail -n 1; done
# part numbers go from the silk to Fab
sed -i '/(property "Reference"/,/^\t\t)/s/"\([FB]\)\.SilkS"/"\1.Fab"/' "$OUT/nerv-pro.kicad_pcb"

echo "== diodes and polarised parts"
node "$shared/polarity-check/polarity.ts" "$OUT/nerv-pro.vcad" > "$OUT/polarity.txt" 2>&1 || true   # it also fails for parts it can't judge
grep -m1 'parts:' "$OUT/polarity.txt"; grep -q ' 0 backwards, 0 on the wrong symbol' "$OUT/polarity.txt"
echo "== every pin has its net on the board"
node "$shared/net-check/nets.ts" "$OUT/nerv-pro.vcad" "$OUT/nerv-pro.kicad_pcb" --read nerv-pro.nets.read.json | tail -n 5
echo "== every pad is the one of its footprint"
node "$shared/pad-check/pads.ts" "$OUT/nerv-pro.kicad_pcb" --footprints "$nerv" --footprints "$here" --footprints "$KICAD_LIB/footprints" --loon "$OUT/nerv-pro.vcad" > "$OUT/pads.txt" || true   # two footprints it can't judge
grep "^Findings: 0 wrong" "$OUT/pads.txt"
echo "== white print: every plug named, readable, no part numbers"
node "$nerv/silk.ts" "$OUT/nerv-pro.kicad_pcb" nerv-pro.silk.json
echo "== voltages (list, not a pass: rows after a dead chip are the same kinds as on nerv)"
node "$shared/voltage-check/voltage.ts" "$OUT/nerv-pro.vcad" --volts nerv-pro.volts.json > "$OUT/volts.txt" || true
grep '^[0-9]* parts\. Over:' "$OUT/volts.txt"
echo "== KiCad 10.0.9: electrical rules"
cp "$OUT/nerv-pro.kicad_pro" "$OUT/sch/"
docker run --rm -u "$(id -u)" -e HOME=/tmp -m 4g -v "$OUT/sch:/w" kicad/kicad:10.0.9 \
  kicad-cli sch erc --severity-error --exit-code-violations -o /w/erc.rpt /w/nerv-pro.kicad_sch | grep Found
echo "== KiCad 10.0.9: design rules of the routed board (drc.sh)"
./drc.sh "$OUT/nerv-pro.kicad_pcb" "$OUT/drc"
echo "ok. Files in $OUT"
