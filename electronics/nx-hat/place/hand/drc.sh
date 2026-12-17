#!/bin/bash
# drc.sh: DRC the hand board with parity; summary + opens list (to drc.json / opens.txt beside the board)
cd "$(dirname "$0")/board"
K=/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli
cp ../../../nx_hat.kicad_sch nx_hat_hand.kicad_sch
$K pcb drc --format json --schematic-parity -o drc.json nx_hat_hand.kicad_pcb >/dev/null 2>&1
python3 - <<'P'
import json, collections
d = json.load(open('drc.json'))
v = collections.Counter(x['type'] for x in d['violations'])
print('open', len(d['unconnected_items']), 'parity', len(d.get('schematic_parity', [])), dict(v))
for x in d['violations']:
    if x['type'] in ('shorting_items', 'clearance', 'hole_clearance', 'copper_edge_clearance', 'tracks_crossing', 'hole_to_hole'):
        print(' ', x['type'], ' | '.join(i['description'] + ' @(%.2f,%.2f)' % (i['pos']['x'], i['pos']['y']) for i in x['items']))
P
python3 ../opens.py drc.json > opens.txt
