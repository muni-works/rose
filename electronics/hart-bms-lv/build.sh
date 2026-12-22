#!/bin/sh
# hart-bms-lv: loon -> KiCad schematic via vcad (no Python).
#   ./build.sh                 schematic
#   ./build.sh width [board]   every power net wide enough for its current (list in the loon); zones must be filled
set -e
CALLER=$PWD
cd "$(dirname "$0")"

if [ "$1" = width ]; then
  board=${2:-$PWD/hart_bms_lv.kicad_pcb}
  case "$board" in /*) ;; *) board="$CALLER/$board" ;; esac
  exec ../hart-bms-hv/build.sh width-tool "$PWD/hart_bms_lv.loon" "$board"
fi
VCAD=${VCAD:-/home/cam/fanout/target/release/vcad}
KICAD_SYMS=${KICAD_SYMS:-/home/cam/fanout/kicad-symbols}
KICAD_FPS=${KICAD_FPS:-/home/cam/fanout/kicad-footprints}

# vcad takes a single dir for VCAD_KICAD_SYMBOLS and VCAD_KICAD_FOOTPRINTS; stage std + local libs in /tmp
SYM_STAGE="${TMPDIR:-/tmp}/hart-bms-lv-syms"
rm -rf "$SYM_STAGE"
mkdir -p "$SYM_STAGE"
if [ -d "$KICAD_SYMS" ]; then
  ln -s "$KICAD_SYMS"/*.kicad_sym "$SYM_STAGE"/
fi
ln -sf "$(pwd)/lib"/*.kicad_sym "$SYM_STAGE"/

FP_STAGE="${TMPDIR:-/tmp}/hart-bms-lv-fps"
rm -rf "$FP_STAGE"
mkdir -p "$FP_STAGE"
if [ -d "$KICAD_FPS" ]; then
  ln -s "$KICAD_FPS"/*.pretty "$FP_STAGE"/
fi
ln -s "$(cd ../limb-controller && pwd)/art.pretty" "$FP_STAGE"/
ln -s "$(pwd)/lib/hart_bms.pretty" "$FP_STAGE"/

export VCAD_KICAD_SYMBOLS="$SYM_STAGE"
export VCAD_KICAD_FOOTPRINTS="$FP_STAGE"

"$VCAD" export hart_bms_lv.loon hart_bms_lv.kicad_sch

if [ -n "${KICAD_CLI:-}" ] && [ -x "$KICAD_CLI" ]; then
  "$KICAD_CLI" sch erc --severity-error --exit-code-violations -o erc.rpt hart_bms_lv.kicad_sch
  "$KICAD_CLI" sch export pdf -o hart_bms_lv.pdf hart_bms_lv.kicad_sch
fi
echo ok
