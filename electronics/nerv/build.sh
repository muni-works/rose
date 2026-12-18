#!/bin/sh
# nerv (120x75): loon circuit -> KiCad schematic, checked and rendered. Design only, NOT for fab.
# vcad as nerv v0.3 (vcad-cli on PATH or VCAD=...); KiCad 9.
set -e
cd "$(dirname "$0")"
VCAD=${VCAD:-vcad}
KICAD_CLI=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
export VCAD_KICAD_FOOTPRINTS="$(pwd)${VCAD_KICAD_FOOTPRINTS:+:$VCAD_KICAD_FOOTPRINTS}"
export VCAD_KICAD_SYMBOLS="$(pwd)/lib"
python3 lib/gen_lib.py >/dev/null
python3 lib/gen_3d.py >/dev/null
$VCAD export nerv.loon nerv.kicad_sch
python3 vcad_lib.py nerv.kicad_sch >/dev/null
python3 lib/sch_attrs.py nerv.kicad_sch >/dev/null
python3 netcheck.py nerv.loon nerv.kicad_sch
$KICAD_CLI sch erc --severity-all -o erc_all.rpt nerv.kicad_sch >/dev/null 2>&1 || true
$KICAD_CLI sch erc --severity-error --exit-code-violations -o erc.rpt nerv.kicad_sch >/dev/null 2>&1
$KICAD_CLI sch export pdf -o nerv.pdf nerv.kicad_sch >/dev/null 2>&1
grep -E "^\*\* ERC messages|Errors|Warnings" erc_all.rpt | tail -2
# board: placement + art from nerv.loon, then the finish (black mask, white silk, ENIG) and DRC (unrouted nets expected)
$VCAD export nerv.loon place/nerv_placed.kicad_pcb >/dev/null
python3 place/finish.py place/nerv_placed.kicad_pcb >/dev/null
$KICAD_CLI pcb drc --severity-error -o place/drc.rpt place/nerv_placed.kicad_pcb >/dev/null 2>&1 || true
grep -o "^\[[a-z_]*\]" place/drc.rpt | sort | uniq -c
echo ok
