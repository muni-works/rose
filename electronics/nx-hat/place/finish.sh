#!/bin/sh
# Finish a vcad-routed nx-hat board (from limb-controller/v03/place/finish.sh): through vias only, drop router
# leftovers, close what is still open (v0.2's closers, v0.3's 6-layer port), rip-up, then DRC (no exclusions, parity).
#   place/finish.sh <routed.kicad_pcb>       (works in place; writes drc.rpt beside it)
set -e
here=$(cd "$(dirname "$0")" && pwd); B=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); D=$(dirname "$B")
K=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
KP=${KICAD_PY:-$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3 | head -1)}
q() { "$KP" "$@" 2>/dev/null | grep -v -e swig -e assert; }
cp "$here/../nx_hat.kicad_sch" "${B%.kicad_pcb}.kicad_sch"; python3 "$here/pro_rules.py" "${B%.kicad_pcb}.kicad_pro"
cd "$D"; rm -f added.txt; set +e
q "$here/through_vias.py" "$B"
for _ in 1 2 3 4 5; do
  $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
  n=$(q "$here/drop_dangling.py" "$B" drc.json | grep -E '^[0-9]+$' | tail -1)
  [ "${n:-0}" = 0 ] && break; echo "dropped $n dangling"; q "$here/fill_zones.py" "$B" >/dev/null
done
for tool in close_unconnected astar_fix astar_fix ${RIPUP:+ripup astar_fix}; do
  for _ in 1 2 3; do
    $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
    n=$(q "$here/$tool.py" "$B" drc.json | grep -E '^[0-9]+$' | tail -1)
    [ "${n:-0}" = 0 ] && break
    q "$here/fill_zones.py" "$B" >/dev/null
    $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
    bad=$(q "$here/drop_added.py" "$B" drc.json | grep -E '^[0-9]+$' | tail -1)
    echo "$tool: closed $n (removed $bad that broke a rule)"
    q "$here/fill_zones.py" "$B" >/dev/null
  done
done
rm -f drc.json
$K pcb drc --schematic-parity --all-track-errors -o drc.rpt "$B" >/dev/null 2>&1 || true
grep -E "Found" drc.rpt
