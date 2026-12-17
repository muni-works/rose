#!/bin/sh
# Negotiated finish: astar with forced rip-up (ripped neighbours left open, re-queued next pass), A* re-closes,
# DRC drops anything bad, keep the best.   place/force_loop.sh <board> [rounds]
here=$(cd "$(dirname "$0")" && pwd); B=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); D=$(dirname "$B"); N=${2:-10}
K=${KICAD_CLI:-/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli}
KP=${KICAD_PY:-$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3 | head -1)}
q() { "$KP" "$@" 2>>"$D/force_hand.log" | grep -v -e swig -e assert; }
cd "$D"; BEST=${B%.kicad_pcb}.best.kicad_pcb
drc() { $K pcb drc --format json -o drc.json "$B" >/dev/null 2>&1; }
clean() { drc; q "$here/drop_added.py" "$B" drc.json >/dev/null; q "$here/drop_shorts.py" "$B" drc.json >/dev/null; q "$here/drop_dangling.py" "$B" drc.json >/dev/null; q "$here/fill_zones.py" "$B" >/dev/null; }
score() { drc; python3 -c "
import json; r=json.load(open('drc.json')); v=r.get('violations',[])
u=len(r.get('unconnected_items',[])); s=sum(1 for x in v if x['type'] in ('shorting_items','clearance','hole_clearance','tracks_crossing'))
print(u+3*s, u, s)"; }
set -- $(score); best=$1; cp "$B" "$BEST"; echo "start $*" | tee -a force_loop.log
i=0; while [ $i -lt $N ]; do i=$((i+1)); rm -f added.txt
  echo "== round $i" >> force_hand.log
  drc; ASTAR_FORCE=1 ASTAR_WIN=${W:-5} q "$here/astar_fix.py" "$B" drc.json >/dev/null; q "$here/fill_zones.py" "$B" >/dev/null; clean
  for w in 3 5 8; do drc; ASTAR_WIN=$w q "$here/astar_fix.py" "$B" drc.json >/dev/null; q "$here/fill_zones.py" "$B" >/dev/null; clean; done
  set -- $(score); echo "round $i: score $1 unconnected $2 shorts+clear $3" | tee -a force_loop.log
  if [ "$1" -lt "$best" ]; then best=$1; cp "$B" "$BEST"; elif [ "$1" -gt $((best + 15)) ]; then cp "$BEST" "$B"; fi
done
echo "best $best -> $BEST" | tee -a force_loop.log
