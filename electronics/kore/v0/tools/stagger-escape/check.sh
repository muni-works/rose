#!/bin/sh
# DRC the paper escape: swap it in for the Loon's fanout block, export, check in KiCad 10.0.9.
#   VCAD=<vcad> VCAD_KICAD_SYMBOLS=.. VCAD_KICAD_FOOTPRINTS=.. check.sh kore.loon escape.loon <out dir>
set -e
V0=$(cd "$(dirname "$0")/../.." && pwd); mkdir -p "$3"; O=$(cd "$3" && pwd)
{ sed '/^;; ---- fanout (fanout.py)/,$d' "$1"; echo ';; ---- fanout (fanout.py)'; cat "$2"; echo ';; ---- end fanout'
  sed '1,/^;; ---- end fanout/d' "$1"; } > "$O/escape.loon"
"$VCAD" export "$O/escape.loon" "$O/escape.kicad_pcb" > "$O/export.log" 2>&1
# vcad's export labels a Loon In1-In2 microvia "blind"; KiCad then applies the through-via limits
perl -0pi -e 's{\(via blind(\s+\(at [^)]*\)\s*\(size 0\.25\)\s*\(drill 0\.1\)\s*\(layers "In1\.Cu" "In2\.Cu"\))}{(via micro$1}g' "$O/escape.kicad_pcb"
cp "$V0/kore.kicad_pro" "$O/escape.kicad_pro"; cp "$V0/kore.kicad_dru" "$O/escape.kicad_dru"
docker run --rm -u "$(id -u):$(id -g)" -e HOME=/tmp -v "$O:/w" -w /w kicad/kicad:10.0.9 \
  kicad-cli pcb drc --severity-all --refill-zones --save-board --format json -o escape.json escape.kicad_pcb
jq -c '[.violations[].type]|group_by(.)|map({(.[0]):length})|add' "$O/escape.json"
