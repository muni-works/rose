#!/bin/sh
# hart-bms-hv: loon -> KiCad schematic via vcad (no Python).
set -e
cd "$(dirname "$0")"
VCAD=${VCAD:-/home/cam/fanout/target-main/release/vcad}  # vcad main build (>= #1301: through-only plane drops)
KICAD_SYMS=${KICAD_SYMS:-/home/cam/fanout/kicad-symbols}
KICAD_FPS=${KICAD_FPS:-/home/cam/fanout/kicad-footprints}

SYM_STAGE="${TMPDIR:-/tmp}/hart-bms-hv-syms"
rm -rf "$SYM_STAGE"
mkdir -p "$SYM_STAGE"
if [ -d "$KICAD_SYMS" ]; then
  ln -s "$KICAD_SYMS"/*.kicad_sym "$SYM_STAGE"/
fi
ln -sf "$(cd ../hart-bms-lv/lib && pwd)"/*.kicad_sym "$SYM_STAGE"/
ln -sf "$(pwd)/lib"/*.kicad_sym "$SYM_STAGE"/

FP_STAGE="${TMPDIR:-/tmp}/hart-bms-hv-fps"
rm -rf "$FP_STAGE"
mkdir -p "$FP_STAGE"
if [ -d "$KICAD_FPS" ]; then
  ln -s "$KICAD_FPS"/*.pretty "$FP_STAGE"/
fi
ln -sf "$(cd ../hart-bms-lv/lib/hart_bms.pretty && pwd)" "$FP_STAGE"/
ln -sf "$(pwd)/lib/hart_bms_hv.pretty" "$FP_STAGE"/

export VCAD_KICAD_SYMBOLS="$SYM_STAGE"
export VCAD_KICAD_FOOTPRINTS="$FP_STAGE"

"$VCAD" export hart_bms_hv.loon hart_bms_hv.kicad_sch
echo "ok: exported hart_bms_hv.kicad_sch"
