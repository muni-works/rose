#!/bin/sh
# Iterate small rip-ups + A* closes on a finished board; keep the best (fewest unconnected + shorts + clearance).
#   place/close_loop.sh <board.kicad_pcb> [rounds]      writes <board>.best.kicad_pcb and close_loop.log beside it
here=$(cd "$(dirname "$0")" && pwd); B=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); D=$(dirname "$B"); N=${2:-12}
K=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
KP=${KICAD_PY:-$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3 | head -1)}
q() { "$KP" "$@" 2>/dev/null | grep -v -e swig -e assert; }
cd "$D"; BEST=${B%.kicad_pcb}.best.kicad_pcb
score() { $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
  python3 -c "
import json; r=json.load(open('drc.json')); v=r.get('violations',[])
u=len(r.get('unconnected_items',[])); s=sum(1 for x in v if x['type'] in ('shorting_items','clearance','hole_clearance','tracks_crossing'))
d=sum(1 for x in v if x['type'] in ('track_dangling','via_dangling')); print(u+3*s, u, s, d)"; }
set -- $(score); best=$1; cp "$B" "$BEST"; echo "start score $* (score unconnected shorts+clear dangling)" | tee -a close_loop.log
i=0; while [ $i -lt $N ]; do i=$((i+1))
  q "$here/drop_shorts.py" "$B" drc.json >/dev/null
  r=$(echo "0.4 0.6 0.8 1.0 0.5 1.2" | cut -d' ' -f$(( (i-1)%6+1 ))); m=$(echo "40 80 120 60 200 100" | cut -d' ' -f$(( (i-1)%6+1 )))
  $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
  RIP=$r RIPMAX=$m q "$here/ripup.py" "$B" drc.json >/dev/null; q "$here/fill_zones.py" "$B" >/dev/null
  for _ in 1 2; do
    $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1; q "$here/astar_fix.py" "$B" drc.json >/dev/null
    q "$here/fill_zones.py" "$B" >/dev/null; $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1
    q "$here/drop_added.py" "$B" drc.json >/dev/null; q "$here/drop_dangling.py" "$B" drc.json >/dev/null; q "$here/fill_zones.py" "$B" >/dev/null
  done
  set -- $(score); echo "round $i (rip $r/$m): score $1 unconnected $2 shorts+clear $3 dangling $4" | tee -a close_loop.log
  if [ "$1" -lt "$best" ]; then best=$1; cp "$B" "$BEST"; else cp "$BEST" "$B"; fi
done
rm -f drc.json; echo "best $best -> $BEST" | tee -a close_loop.log
