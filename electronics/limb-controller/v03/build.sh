#!/bin/sh
# nerv v0.3: loon circuit -> KiCad schematic, checked and rendered. Design only, NOT for fab.
# vcad pinned at a5205cb (vcad-cli built from that tree); KiCad 9.
set -e
cd "$(dirname "$0")"
VCAD=${VCAD:-vcad}
KICAD_CLI=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
# footprints: this folder (nerv.pretty), ../ (art.pretty: shield frame), ../../brand (muni.pretty)
export VCAD_KICAD_FOOTPRINTS="$(pwd):$(cd .. && pwd):$(cd ../../brand && pwd)${VCAD_KICAD_FOOTPRINTS:+:$VCAD_KICAD_FOOTPRINTS}"
export VCAD_KICAD_SYMBOLS="$(pwd)/lib"     # one directory: lib/nerv.kicad_sym ("nerv:...")
python3 lib/gen_lib.py >/dev/null
$VCAD export nerv.loon nerv.kicad_sch
python3 vcad_lib.py nerv.kicad_sch >/dev/null                   # sym-lib-table target for vcad:<ref>
python3 lib/sch_attrs.py nerv.kicad_sch >/dev/null                # PWR_FLAGs off board/BOM, holes off BOM (parity)
python3 ../netcheck.py nerv.loon nerv.kicad_sch                      # every pin on its loon net, nothing merged
$KICAD_CLI sch erc --severity-all -o erc_all.rpt nerv.kicad_sch >/dev/null 2>&1 || true
$KICAD_CLI sch erc --severity-error --exit-code-violations -o erc.rpt nerv.kicad_sch >/dev/null 2>&1
$KICAD_CLI sch export pdf -o nerv.pdf nerv.kicad_sch >/dev/null 2>&1
grep -E "^\*\* ERC messages|Errors|Warnings" erc_all.rpt | tail -2
echo ok
