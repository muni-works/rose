#!/bin/sh
# finish.sh without the closers (close_unconnected / astar_fix): stackup, through vias, pour stitching,
# drop router leftovers, parity names, DRC. What stays open is hand-routed with place/hand/.
#   place/hand/finish_hand.sh <routed.kicad_pcb>
here=$(cd "$(dirname "$0")/.." && pwd); B=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); D=$(dirname "$B")
K=/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli
KP=$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3 | head -1)
q() { "$KP" "$@" 2>/dev/null | grep -v -e swig -e assert -e Debug; }
P=${B%.kicad_pcb}.kicad_pro; [ -f "$P" ] || cp "$here/nerv_routed.kicad_pro" "$P"
cp "$here/../nerv.kicad_sch" "${B%.kicad_pcb}.kicad_sch"; cp "$here/../sym-lib-table" "$here/../fp-lib-table" "$D/" 2>/dev/null
ln -sfn "$here/../nerv.pretty" "$D/nerv.pretty"; ln -sfn "$here/../../art.pretty" "$D/art.pretty" 2>/dev/null
cd "$D"
python3 "$here/stackup_2oz.py" "$B"
q "$here/through_vias.py" "$B"
q "$here/stitch.py" "$B" "$B"
for _ in 1 2 3 4 5; do
  $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
  n=$(q "$here/drop_dangling.py" "$B" drc.json | grep -E '^[0-9]+$' | tail -1)
  [ "${n:-0}" = 0 ] && break; q "$here/fill_zones.py" "$B" >/dev/null
done
q "$here/fix_parity.py" "$B" "${B%.kicad_pcb}.kicad_sch" >/dev/null
q "$here/fill_zones.py" "$B" >/dev/null
$K pcb drc --schematic-parity --format json -o drc.json "$B" >/dev/null 2>&1
python3 -c "import json;d=json.load(open('drc.json'));print('open',len(d['unconnected_items']),'viol',len(d['violations']),'parity',len(d['schematic_parity']))"
