#!/bin/sh
# dc.sh export.json : all power paths, 6 workers
cd /tmp/a3tools/pw; export OMP_NUM_THREADS=1 OPENBLAS_NUM_THREADS=1
for g in "P1_SH,P1_SRC,P1_OUT,P2_SH .05" "P2_SRC,P2_OUT,P3_SH,P3_SRC,P3_OUT .05" "P4_SH,P4_SRC,P4_OUT,P5_SH,P5_SRC,P5_OUT .05" "VIN_RAW,VIN_F,VIN,VIN_S .1" "VBUS48 .2" "GND .2"; do set -- "$1" $g; nice -n 10 timeout 100 python3 dcq.py "$1" $2 $3 > dc_$(echo $2|cut -c1-5).out 2>&1 & done; wait; cat dc_*.out; rm -f dc_*.out
