#!/bin/sh
# hart-bms-lv: loon -> KiCad schematic via vcad (no Python).
set -e
cd "$(dirname "$0")"
VCAD=${VCAD:-/home/cam/fanout/target/release/vcad}
KICAD_SYMS=${KICAD_SYMS:-/home/cam/fanout/kicad-symbols}

# vcad takes a single VCAD_KICAD_SYMBOLS dir; stage standard libs + local hart_bms.kicad_sym in /tmp
SYM_STAGE="${TMPDIR:-/tmp}/hart-bms-lv-syms"
rm -rf "$SYM_STAGE"
mkdir -p "$SYM_STAGE"
if [ -d "$KICAD_SYMS" ]; then
  ln -s "$KICAD_SYMS"/*.kicad_sym "$SYM_STAGE"/
fi
ln -sf "$(pwd)/lib"/*.kicad_sym "$SYM_STAGE"/

export VCAD_KICAD_SYMBOLS="$SYM_STAGE"
export VCAD_KICAD_FOOTPRINTS="$(cd ../limb-controller && pwd)${VCAD_KICAD_FOOTPRINTS:+:$VCAD_KICAD_FOOTPRINTS}"

"$VCAD" export hart_bms_lv.loon hart_bms_lv.kicad_sch

if [ -n "${KICAD_CLI:-}" ] && [ -x "$KICAD_CLI" ]; then
  "$KICAD_CLI" sch erc --severity-error --exit-code-violations -o erc.rpt hart_bms_lv.kicad_sch
  "$KICAD_CLI" sch export pdf -o hart_bms_lv.pdf hart_bms_lv.kicad_sch
fi
echo ok
