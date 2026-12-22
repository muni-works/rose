#!/bin/sh
# drc10.sh board.kicad_pcb : KiCad 10.0.9 refill DRC on a scratch copy with the board's committed rules, by type
d=$(mktemp -d /tmp/a3tools/drcXXXX); cp "$1" $d/b.kicad_pcb; cp /tmp/rose_pwr/electronics/nerv/place/nerv_card_fin.kicad_pro $d/b.kicad_pro
nice -n 10 docker run --rm --cpus 4 -u $(id -u) -e HOME=/tmp -v $d:/w kicad/kicad:10.0.9 kicad-cli pcb drc --refill-zones --severity-all --format json -o /w/drc.json --save-board /w/b.kicad_pcb >/dev/null 2>&1
python3 - $d <<'P'
import json,collections,sys
d=json.load(open(sys.argv[1]+'/drc.json')); c=collections.Counter((v['type'],v['severity']) for v in d['violations'])
print(sys.argv[1]); [print('  ',k,n) for k,n in c.most_common()]; print('   shorting',sum(n for k,n in c.items() if k[0]=='shorting_items'),'crossing',sum(n for k,n in c.items() if k[0]=='tracks_crossing'),'unconnected',len(d['unconnected_items']))
P
