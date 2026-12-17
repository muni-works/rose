#!/bin/sh
# loon circuit -> KiCad schematic, checked and rendered. Needs vcad (loon circuits, .kicad_sch export) and KiCad 9.
# Stuffing variant: VARIANT=head (default) or VARIANT=nerv, TIER=pro (default) | max | mini, sets DNP fields
# (stuff.py, VARIANTS.md).
set -e
cd "$(dirname "$0")"
VCAD=${VCAD:-vcad}
KICAD_CLI=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
python3 lib/gen_syms.py >/dev/null
export VCAD_KICAD_SYMBOLS="$(pwd)/lib"
export VCAD_KICAD_FOOTPRINTS="$(pwd)/lib"
$VCAD export nx_hat.loon nx_hat.kicad_sch
python3 lib/sch_attrs.py nx_hat.kicad_sch >/dev/null                # PWR_FLAGs off board/BOM, holes off BOM (parity)
python3 stuff.py nx_hat.loon nx_hat.kicad_sch "${VARIANT:-head}" "${TIER:-pro}"
python3 netcheck.py nx_hat.loon nx_hat.kicad_sch
$KICAD_CLI sch erc --severity-error --exit-code-violations -o erc.rpt nx_hat.kicad_sch 2>/dev/null
$KICAD_CLI sch export pdf -o nx_hat.pdf nx_hat.kicad_sch 2>/dev/null
echo ok
