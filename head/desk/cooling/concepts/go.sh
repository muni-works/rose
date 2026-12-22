#!/bin/bash
# go.sh SIZE [forms...]: builds and renders each form on its own, side by side
cd /tmp/skul-loon/concept; S=$1; shift; F="${*:-0 1 2 3}"
nice -n 15 rustc --edition 2021 -O -o heads heads.rs 2>&1 | grep -E '^error' -A8 && exit 1
R=/tmp/skul-cooling/head/desk/loon/skul-mini-rings.loon
for c in $F; do nice -n 15 ./heads c$c.ppm $R $S $c > c$c.log 2>&1 & done; wait
grep -h "form" c${F##* }.log | sort -u
ffmpeg -loglevel error -y -i c0.ppm -i c1.ppm -i c2.ppm -i c3.ppm -filter_complex hstack=4 t.png
