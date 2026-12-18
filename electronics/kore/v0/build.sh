#!/bin/sh
# kore v0: tables -> loon -> KiCad schematic, checked and plotted (brain's flow). Needs the vcad CLI.
set -e
cd "$(dirname "$0")"
VCAD=${VCAD:-vcad}
KICAD_CLI=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
export VCAD_KICAD_SYMBOLS="$(pwd)/lib"
export VCAD_KICAD_FOOTPRINTS="$(pwd)${VCAD_KICAD_FOOTPRINTS:+:$VCAD_KICAD_FOOTPRINTS}"
python3 lib/gen_lib.py
python3 gen_kore.py
$VCAD export kore.loon kore.kicad_sch
python3 ../../limb-controller/netcheck.py kore.loon kore.kicad_sch
$KICAD_CLI sch erc --severity-error -o erc.rpt kore.kicad_sch >/dev/null 2>&1 || true
grep -E "^\[" erc.rpt | sed 's/:.*//' | sort | uniq -c
$KICAD_CLI sch export pdf -o kore.pdf kore.kicad_sch >/dev/null 2>&1
echo ok
