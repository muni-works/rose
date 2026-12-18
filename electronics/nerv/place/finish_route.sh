#!/bin/sh
# Finish a vcad-routed nerv board (v0.3's flow with nerv's paths): add/fill pours, through vias, stitch HV nets,
# drop router leftovers, close what is open, then DRC. place/finish_route.sh [in] [out]
set -e
cd "$(dirname "$0")"
IN=${1:-nerv_routed.kicad_pcb}; B=${2:-nerv_fin.kicad_pcb}; T=tools
K=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
KP=${KICAD_PY:-$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3 | head -1)}
q() { "$KP" "$@" 2>/dev/null | grep -v -e swig -e assert; }
cp "$IN" "$B"; cp nerv_placed.kicad_pro "${B%.kicad_pcb}.kicad_pro"
set +e
q add_pours.py "$B"
# through vias come from the router now (vcad stitch_spans patched to honor through-only)
q $T/stitch.py "$B" "$B"
for _ in 1 2 3 4 5; do
  $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
  n=$(q $T/drop_dangling.py "$B" drc.json | grep -E '^[0-9]+$' | tail -1)
  [ "${n:-0}" = 0 ] && break; echo "dropped $n dangling"; q $T/fill_zones.py "$B" >/dev/null
done
for tool in close_unconnected astar_fix astar_fix; do
  for _ in 1 2 3; do
    $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
    n=$(q $T/$tool.py "$B" drc.json | grep -E '^[0-9]+$' | tail -1)
    [ "${n:-0}" = 0 ] && break
    q $T/fill_zones.py "$B" >/dev/null
    $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
    bad=$(q $T/drop_added.py "$B" drc.json | grep -E '^[0-9]+$' | tail -1)
    echo "$tool: closed $n (removed $bad that broke a rule)"
    q $T/fill_zones.py "$B" >/dev/null
  done
done
rm -f drc.json
$K pcb drc --all-track-errors -o drc_fin.rpt "$B" >/dev/null 2>&1 || true
grep -E "Found" drc_fin.rpt; grep -oE "^\[[a-z_]+\]" drc_fin.rpt | sort | uniq -c
