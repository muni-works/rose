#!/bin/sh
# Finish a vcad-routed nerv v0.3 board: 2 oz stackup, pour stitching, drop router leftovers,
# close what is still open (v0.2's closers, ported to F/In2/B), then DRC (no exclusions, parity).
#   place/finish.sh <routed.kicad_pcb>       (works in place; writes drc.rpt beside it)
set -e
here=$(cd "$(dirname "$0")" && pwd); B=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); D=$(dirname "$B")
K=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
KP=${KICAD_PY:-$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3 | head -1)}
q() { "$KP" "$@" 2>/dev/null | grep -v -e swig -e assert; }
P=${B%.kicad_pcb}.kicad_pro; [ -f "$P" ] || cp "$here/nerv_routed.kicad_pro" "$P"
cp "$here/../nerv.kicad_sch" "${B%.kicad_pcb}.kicad_sch"; cp "$here/../sym-lib-table" "$here/../fp-lib-table" "$D/" 2>/dev/null || true
ln -sfn "$here/../nerv.pretty" "$D/nerv.pretty"; ln -sfn "$here/../../art.pretty" "$D/art.pretty" 2>/dev/null
cd "$D"; rm -f added.txt; set +e
python3 "$here/stackup_2oz.py" "$B"
if [ "${THROUGH:-0}" = 1 ]; then q "$here/through_vias.py" "$B"; fi   # vcad writes blind/micro plane drops: see STATUS
q "$here/stitch.py" "$B" "$B"
for _ in 1 2 3 4 5; do
  $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
  n=$(q "$here/drop_dangling.py" "$B" drc.json | grep -E '^[0-9]+$' | tail -1)
  [ "${n:-0}" = 0 ] && break; echo "dropped $n dangling"; q "$here/fill_zones.py" "$B" >/dev/null
done
for tool in close_unconnected astar_fix astar_fix; do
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
q "$here/fix_parity.py" "$B" "${B%.kicad_pcb}.kicad_sch" >/dev/null
$K pcb drc --schematic-parity --all-track-errors -o drc.rpt "$B" >/dev/null 2>&1 || true
grep -E "Found" drc.rpt
