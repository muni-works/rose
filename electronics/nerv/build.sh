#!/bin/bash
# nerv: the Loon file -> KiCad schematic and board, then every check that needs no routing.
# Stops at the first failed check. Takes about half a minute.
#   VCAD       vcad program
#   KICAD_LIB  folder with symbols/ and footprints/ out of the kicad/kicad:10.0.9 image
#   OUT        where the files go (default: a new temporary folder). Nothing in the repo is changed
set -euo pipefail
cd "$(dirname "$0")"
here=$PWD; shared=$here/../../shared
VCAD=${VCAD:-vcad}; : "${KICAD_LIB:?folder with the KiCad 10.0.9 symbols/ and footprints/}"
OUT=${OUT:-$(mktemp -d)}; mkdir -p "$OUT/fp" "$OUT/sym" "$OUT/sch"
ln -sfn "$KICAD_LIB"/footprints/*.pretty "$OUT/fp/"; ln -sfn "$here/nerv.pretty" "$OUT/fp/nerv.pretty"
ln -sfn "$KICAD_LIB"/symbols/*.kicad_sym "$OUT/sym/"; ln -sfn "$here/lib/nerv.kicad_sym" "$OUT/sym/nerv.kicad_sym"
export VCAD_KICAD_SYMBOLS=$OUT/sym VCAD_KICAD_FOOTPRINTS=$OUT/fp
step() { echo; echo "== $1"; }
last() { # name, lines to show, command: show the end of the report, stop if the command failed
  local n=$1 k=$2; shift 2
  if "$@" > "$OUT/$n.txt" 2>&1; then tail -n "$k" "$OUT/$n.txt"; else tail -n 40 "$OUT/$n.txt"; echo "FAILED: $n, see $OUT/$n.txt"; exit 1; fi
}

step "export"
for f in nerv.vcad nerv.kicad_pcb sch/nerv.kicad_sch; do "$VCAD" export nerv.loon "$OUT/$f" --no-cache | tail -n 1; done
# vcad only keeps part numbers off the front silk; the ones on the back go to Fab here
sed -i '/(property "Reference"/,/^\t\t)/s/"\([FB]\)\.SilkS"/"\1.Fab"/' "$OUT/nerv.kicad_pcb"
# nor does it write the layer stack
node stack.ts nerv.stack.json "$OUT/nerv.kicad_pcb"

step "diodes and polarised parts the right way round"
node "$shared/polarity-check/polarity.ts" "$OUT/nerv.vcad" > "$OUT/polarity.txt" 2>&1 || true   # it also fails for parts it can't judge
grep -m1 'parts:' "$OUT/polarity.txt" || true
grep -q ' 0 backwards, 0 on the wrong symbol' "$OUT/polarity.txt" || { echo "FAILED: polarity"; exit 1; }

step "every pin of every part has its net on the board"
last nets 3 node "$shared/net-check/nets.ts" "$OUT/nerv.vcad" "$OUT/nerv.kicad_pcb" --read nerv.nets.read.json

step "every pad is the one of its KiCad 10.0.9 footprint"
last pads 3 node "$shared/pad-check/pads.ts" "$OUT/nerv.kicad_pcb" --footprints "$here" --footprints "$KICAD_LIB/footprints" --loon "$OUT/nerv.vcad"

step "voltages: only the rows explained in STATUS.md may be over"
node "$shared/voltage-check/voltage.ts" "$OUT/nerv.vcad" --volts nerv.volts.json > "$OUT/volts.txt" || true
grep -q '^[0-9]* parts\. Over:' "$OUT/volts.txt" || { echo "FAILED: voltage check didn't run"; exit 1; }
awk '/^OVER/{r=$2; getline; sub(/^ +/,""); print r": "$0}' "$OUT/volts.txt" | LC_ALL=C sort > "$OUT/volts.over"
if ! diff <(LC_ALL=C sort nerv.volts.over) "$OUT/volts.over"; then echo "FAILED: rows changed (> new, < gone)"; exit 1; fi
echo "$(wc -l < "$OUT/volts.over") rows over, all known. Not a pass: they are signed as known faults in nerv.signed.json"

step "one part shorted: pack voltage may not reach the stop button's path"
last bridges 2 node "$shared/bridge-check/bridge.ts" "$OUT/nerv.vcad" --high VIN_RAW --high VBUS48 --high PC48 --high VIN_BK \
  --high P1_OUT --high P2_OUT --high P3_OUT --high P4_OUT --read nerv.bridges.json

step "silk: Cam's art and the plug names, readable, no part numbers"
last silk 1 node silk.ts "$OUT/nerv.kicad_pcb"

step "every part named in STATUS.md and in the fault notes is on the board"
grep -o '(property "Reference" "[^"]*"' "$OUT/nerv.kicad_pcb" | cut -d'"' -f4 | sort -u > "$OUT/refs"
# lines about a part that was taken off say "removed"; P[A-H]0-15 are pins of U7
{ grep -v 'removed' STATUS.md | grep -o '`[A-Z]\{1,3\}[0-9]\{1,3\}`' | tr -d '`'
  grep -ho '"why": "[^"]*"' nerv.volts.json nerv.bridges.json | grep -oE '\b(C|D|F|J|L|Q|R|RS|U|Y)[0-9]{1,3}\b'
} | grep -vE '^P[A-H][0-9]+$' | sort -u > "$OUT/named"
if comm -23 "$OUT/named" "$OUT/refs" | grep .; then echo "FAILED: named, but not on the board"; exit 1; fi
echo "$(wc -l < "$OUT/named") names, all on the board"

step "KiCad 10.0.9 electrical rules"
docker run --rm -u "$(id -u)" -e HOME=/tmp -m 4g -v "$OUT/sch:/w" kicad/kicad:10.0.9 \
  kicad-cli sch erc --severity-error --exit-code-violations -o /w/erc.rpt /w/nerv.kicad_sch | tail -n 2

echo; echo "ok. Files in $OUT. Not covered: copper (DRC), footprints against the makers' drawings (lands.ts)"
