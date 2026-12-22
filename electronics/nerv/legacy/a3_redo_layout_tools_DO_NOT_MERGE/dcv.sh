#!/bin/sh
# dc.sh export.json : all power paths, 6 workers
cd /tmp/a3tools/pw; export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
for g in "VIN_RAW,VIN_F .1"; do set -- "$1" $g; nice -n 10 timeout 100 python3 dcq.py "$1" $2 $3 > dc_$(echo $2|cut -c1-5).out 2>&1 & done; wait; cat dc_*.out; rm -f dc_*.out
