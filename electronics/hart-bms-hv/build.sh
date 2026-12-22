#!/bin/sh
# hart-bms-hv build (no Python).
#   ./build.sh                      loon -> KiCad schematic via vcad
#   ./build.sh check [board] [net]  hart DRC (tools/drc_check.rs), always compiled from this source
#   ./build.sh power [board]        resistance and worst neck of the pack-current paths (tools/power_path.rs)
#   ./build.sh route                autoroute, DRC, and install the board only if DRC passes
# `check` is the one supported way to run the checker: do not copy or reuse /tmp/drc_check*.
set -e
CALLER=$PWD
cd "$(dirname "$0")"

# The binary is named after the hash of its source, so a stale one can never be picked up.
run_tool() {
  tool=$1; shift
  sha=$(sha256sum "tools/$tool.rs" | cut -c1-12)
  bin="${XDG_CACHE_HOME:-$HOME/.cache}/hart/$tool-$sha"
  if [ ! -x "$bin" ]; then
    mkdir -p "$(dirname "$bin")"
    rustc --edition 2021 -O -o "$bin.$$" "tools/$tool.rs" && mv "$bin.$$" "$bin"
  fi
  echo "$tool $sha ($bin)"
  "$bin" "$@"
}

if [ "$1" = check ] || [ "$1" = power ]; then
  board=${2:-$PWD/hart_bms_hv.kicad_pcb}
  case "$board" in /*) ;; *) board="$CALLER/$board" ;; esac
  if [ "$1" = power ]; then run_tool power_path "$board" "${3:-0.2}"; else run_tool drc_check "$board" "${3:-B_NEG}"; fi
  exit
fi
VCAD=${VCAD:-/home/cam/fanout/main-builds/vcad-510680c3}  # pinned read-only vcad main build; target-* dirs get rebuilt from other branches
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

if [ "$1" = route ]; then
  out=$(mktemp -d)
  echo "routing with $VCAD (sha256 $(sha256sum "$VCAD" | cut -c1-12)) -> $out"
  # No wall-clock budgets: otherwise the result depends on machine load.
  VCAD_ROUTE_NO_DEADLINES=1 nice -n 10 "$VCAD" route hart_bms_hv.loon "$out/hart_bms_hv.kicad_pcb"
  run_tool drc_check "$out/hart_bms_hv.kicad_pcb" B_NEG   # set -e: a failing board is not installed
  cp "$out/hart_bms_hv.kicad_pcb" "$out/hart_bms_hv.kicad_pro" .
  echo "ok: installed hart_bms_hv.kicad_pcb"
fi

"$VCAD" export hart_bms_hv.loon hart_bms_hv.kicad_sch
echo "ok: exported hart_bms_hv.kicad_sch"
