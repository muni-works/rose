#!/bin/sh
# Rip-up loop: on a copy, rip other nets near every open end (ripup.py, RIP mm), refill, hand_finish;
# keep the copy only if unconnected drops and no shorts/clearance appear. Usage: rip_loop.sh board.kicad_pcb
set -u
B=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); D=$(dirname "$B"); T=$(cd "$(dirname "$0")" && pwd)
K=/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli
KP=$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3 | head -1)
score() { $K pcb drc --format json -o "$2" "$1" >/dev/null 2>&1; python3 -c "
import json;d=json.load(open('$2'));h=sum(1 for v in d['violations'] if v['type'] in('shorting_items','clearance','hole_clearance'))
print(len(d['unconnected_items']),h)"; }
set -- $(score "$B" "$D/_s.json"); best=$1; hard=$2; echo "start: $best unconnected, $hard hard"
for RIP in 0.6 0.9 1.2 1.6 0.6 0.9 1.2; do
  cp "$B" "$D/_rip.kicad_pcb"; cp "${B%.kicad_pcb}.kicad_pro" "$D/_rip.kicad_pro"
  $K pcb drc --format json -o "$D/_r.json" "$D/_rip.kicad_pcb" >/dev/null 2>&1
  RIP=$RIP $KP "$T/ripup.py" "$D/_rip.kicad_pcb" "$D/_r.json" 2>/dev/null | tail -1
  $KP "$T/fill_zones.py" "$D/_rip.kicad_pcb" >/dev/null 2>&1
  ASTAR_WIN=6 python3 "$T/hand_finish.py" "$D/_rip.kicad_pcb" >/dev/null 2>&1
  set -- $(score "$D/_rip.kicad_pcb" "$D/_s.json"); n=$1; h=$2
  echo "RIP $RIP: $n unconnected, $h hard (best $best)"
  if [ "$n" -lt "$best" ] && [ "$h" -le "$hard" ]; then cp "$D/_rip.kicad_pcb" "$B"; best=$n; echo "  kept"; fi
done
rm -rf "$D/_rip".* "$D/_r.json" "$D/_s.json" "$D/_hand"
echo "end: $best"
