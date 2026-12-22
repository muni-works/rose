#!/bin/sh
# loon -> board -> checks -> route in background
cd /tmp/a3tools/pw; N=/tmp/rose_pwr/electronics/nerv/nerv.loon
./k.sh $PWD/sync.py $N $PWD/base.kicad_pcb $PWD/s3.kicad_pcb all 2>&1 | grep -E 'OVERLAP|moved|rror|parts|CLEARED'
./k.sh /tmp/a3tools/rt_export.py $PWD/s3.kicad_pcb $PWD/s3.json 2>&1 | tail -1
uv run -q --with shapely python clash.py s3.json | grep -vE 'PADBOX B.Cu J(1|3|11|12|13|14) ' &
uv run -q --with shapely python rep.py s3.json prob3.json >/dev/null & wait
../drc10.sh $PWD/s3.kicad_pcb > drc_s3.txt; grep -vE 'silk|lib_foot|text_' drc_s3.txt; python3 ../drcsum.py $(head -1 drc_s3.txt)
