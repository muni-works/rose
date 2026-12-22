#!/bin/sh
cd /tmp/a3tools/pw; ./k.sh $PWD/sync.py /tmp/rose_pwr/electronics/nerv/nerv.loon $PWD/base.kicad_pcb $PWD/s3.kicad_pcb ${1:-all} 2>&1 | grep -E 'OVERLAP|moved|rror'
./k.sh /tmp/a3tools/rt_export.py $PWD/s3.kicad_pcb $PWD/s3.json 2>&1 | tail -1; ./k.sh $PWD/zchk.py $PWD/s3.kicad_pcb > z.txt 2>&1 & 
wait; uv run -q --with shapely python clash.py s3.json | grep -vE 'PADBOX B.Cu J(1|3|11|12|13|14) '; grep -E 'EQUAL|different|^   \(|EQ' z.txt; grep prio z.txt | grep -v 'in 1$'; ./dc.sh s3.json
