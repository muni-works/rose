#!/bin/sh
# Fab package for one finished board: gerbers, drill, CPL, priced BOM per stuffing, notes. No upload, no quote.
#   fab/make_fab.sh <finished.kicad_pcb>
set -e
here=$(cd "$(dirname "$0")" && pwd); HAT=$(dirname "$here"); B=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
K=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
cd "$here"; rm -rf gerbers; mkdir -p gerbers
L="F.Cu,In1.Cu,In2.Cu,In3.Cu,In4.Cu,B.Cu,F.Paste,B.Paste,F.Silkscreen,B.Silkscreen,F.Mask,B.Mask,Edge.Cuts"
$K pcb export gerbers --layers "$L" --subtract-soldermask -o gerbers/ "$B" >/dev/null
$K pcb export drill --format excellon --excellon-separate-th --generate-map --map-format gerberx2 -o gerbers/ "$B" >/dev/null
$K pcb export pos --format csv --units mm --side both -o cpl_all.csv "$B" >/dev/null
(cd gerbers && rm -f ../gerbers.zip && zip -q ../gerbers.zip *)
for v in head nerv; do for t in pro mini; do
  (cd "$HAT" && VARIANT=$v TIER=$t ./build.sh >/dev/null 2>&1)
  $K sch export bom 2>/dev/null --ref-range-delimiter '' --group-by Value,Footprint --fields 'Reference,Value,Footprint,${QUANTITY},${DNP}' \
     --labels 'Refs,Value,Footprint,Qty,DNP' -o raw.csv "$HAT/nx_hat.kicad_sch" >/dev/null
  echo "$v/$t: $(python3 bom_price.py raw.csv bom_${v}_${t}.csv)"
  python3 cpl_filter.py cpl_all.csv raw.csv cpl_${v}_${t}.csv
done; done
rm -f raw.csv cpl_all.csv; (cd "$HAT" && ./build.sh >/dev/null 2>&1)
