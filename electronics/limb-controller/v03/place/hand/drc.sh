#!/bin/sh
KP=$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3|head -1)
"$KP" ../fill_zones.py nerv.kicad_pcb >/dev/null 2>&1
/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli pcb drc --schematic-parity --format json -o drc.json nerv.kicad_pcb >/dev/null 2>&1
python3 - <<'P'
import json,collections;d=json.load(open('drc.json'))
print('open',len(d['unconnected_items']),'viol',len(d['violations']),'parity',len(d['schematic_parity']))
print(collections.Counter(v['type'] for v in d['violations']).most_common())
for v in d['violations']:
  if v['type'] in('clearance','shorting_items','tracks_crossing','hole_clearance','track_width'):print(' ',v['type'],[i['description'][:70] for i in v['items']])
P
