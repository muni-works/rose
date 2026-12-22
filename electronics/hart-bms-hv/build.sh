#!/bin/sh
# hart-bms-hv build (no Python).
#   ./build.sh                      loon -> KiCad schematic via vcad
#   ./build.sh check [board] [net]  hart DRC (tools/drc_check.rs), always compiled from this source
#   ./build.sh route                autoroute, DRC, and install the board only if DRC passes
# `check` is the one supported way to run the checker: do not copy or reuse /tmp/drc_check*.
set -e
CALLER=$PWD
cd "$(dirname "$0")"

# The binary is named after the hash of its source, so a stale one can never be picked up.
drc_check() {
  sha=$(sha256sum tools/drc_check.rs | cut -c1-12)
  bin="${XDG_CACHE_HOME:-$HOME/.cache}/hart/drc_check-$sha"
  if [ ! -x "$bin" ]; then
    mkdir -p "$(dirname "$bin")"
    rustc --edition 2021 -O -o "$bin.$$" tools/drc_check.rs && mv "$bin.$$" "$bin"
  fi
  echo "drc_check $sha ($bin)"
  "$bin" "$@"
}

if [ "$1" = check ]; then
  board=${2:-$PWD/hart_bms_hv.kicad_pcb}
  case "$board" in /*) ;; *) board="$CALLER/$board" ;; esac
  drc_check "$board" "${3:-B_NEG}"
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
  nice -n 10 "$VCAD" route hart_bms_hv.loon "$out/hart_bms_hv.kicad_pcb"
  drc_check "$out/hart_bms_hv.kicad_pcb" B_NEG   # set -e: a failing board is not installed
  cp "$out/hart_bms_hv.kicad_pcb" "$out/hart_bms_hv.kicad_pro" .
  echo "ok: installed hart_bms_hv.kicad_pcb"
fi

"$VCAD" export hart_bms_hv.loon hart_bms_hv.kicad_sch
echo "ok: exported hart_bms_hv.kicad_sch"
