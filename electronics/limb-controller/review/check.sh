#!/bin/sh
# nerv / limb-controller v0.2 review checks. Read-only: works on a scratch copy.
# Pinned: KiCad 9.0.3 (kicad-cli + its bundled python). Verifies hashes first.
set -e
here=$(cd "$(dirname "$0")" && pwd); lc=$(dirname "$here")
K=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
KP=${KICAD_PY:-$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3 | head -1)}
v=$($K version); [ "$v" = 9.0.3 ] || echo "WARNING: kicad-cli $v, review used 9.0.3"
(cd "$lc" && shasum -a 256 -c review/checksums.sha256)
w=$(mktemp -d); cp -R "$lc" "$w/lc"; cp -R "$lc/../brand" "$w/brand"; cd "$w/lc"
$K pcb drc --schematic-parity --all-track-errors -o drc.rpt arm_controller.kicad_pcb >/dev/null 2>&1
$K sch erc -o erc.rpt arm_controller.kicad_sch >/dev/null 2>&1
python3 netcheck.py arm_controller.loon arm_controller.kicad_sch
"$KP" "$here/dfm_screen.py" arm_controller.kicad_pcb 2>/dev/null | grep -v -e swig -e assert > dfm.txt || true
# high-current test: drop every <0.70 mm track on VIN/VBUS_SW/VBUS/BRK_R/GND, refill, count opens
"$KP" "$here/hc_strip.py" arm_controller.kicad_pcb strip hc.kicad_pcb 2>/dev/null | grep removed || true
cp arm_controller.kicad_pro hc.kicad_pro; cp arm_controller.kicad_dru hc.kicad_dru
$K pcb drc -o hc.rpt hc.kicad_pcb >/dev/null 2>&1 || true
grep -E 'Found' drc.rpt hc.rpt; tail -1 erc.rpt
echo "reports in $w/lc (drc.rpt erc.rpt dfm.txt hc.rpt)"
