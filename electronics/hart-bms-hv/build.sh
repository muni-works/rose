#!/bin/sh
# hart-bms-hv build (no Python).
#   ./build.sh                      loon -> KiCad schematic via vcad
#   ./build.sh check [board] [net]  hart DRC (tools/drc_check.rs), always compiled from this source
#   ./build.sh power [board]        resistance and worst neck of the pack-current paths (tools/power_path.rs)
#   ./build.sh fill [board]         KiCad 10.0.9 DRC with zones filled, on a scratch copy; fails on any unexplained finding, broken pack pour, power net too thin for its current (tools/power_width.rs), hand-laid via or trace gone, or other copper in a keepout (tools/hand_copper.rs)
#   ./build.sh route                autoroute, then check + fill + power; installs the board only if all three pass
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
    tmp=$(mktemp -d "$bin.XXXXXX")  # own directory: two builds at once share rustc's temporary names otherwise
    rustc --edition 2021 -O -o "$tmp/$tool" "tools/$tool.rs" && mv "$tmp/$tool" "$bin"
    rmdir "$tmp"
  fi
  echo "$tool $sha ($bin)" >&2
  "$bin" "$@"
}

# KiCad 9 cannot fill zones from the command line, and boards saved by 10 must not be committed: scratch copy only.
fill() {
  f=$(mktemp -d); cp "$1" "$f/b.kicad_pcb"; cp "${1%.kicad_pcb}.kicad_pro" "$f/b.kicad_pro" 2>/dev/null || true; run_tool hand_copper --rules "$PWD/hart_bms_hv.loon" > "$f/b.kicad_dru"; chmod -R a+rwX "$f"
  docker run --rm -v "$f:/w" kicad/kicad:10.0.9 kicad-cli pcb drc --refill-zones --save-board --severity-all --format json -o /w/drc.json /w/b.kicad_pcb
  echo "KiCad 10 report: $f/drc.json"
  jq -r '(.violations[], (.unconnected_items[] | .type = "unconnected_items")) | [.type, .description, (.items[] | .uuid, "\(.description) @\(.pos.x),\(.pos.y)")] | @tsv' "$f/drc.json" > "$f/drc.tsv"
  run_tool pour_fill "$f/b.kicad_pcb" "$f/drc.tsv" || filled=1
  run_tool power_width "$PWD/hart_bms_hv.loon" "$f/b.kicad_pcb" || filled=1
  run_tool hand_copper "$PWD/hart_bms_hv.loon" "$1" "$f/drc.tsv" || filled=1
  return "${filled:-0}"
}

if [ "$1" = width-test ]; then for s in power_width hand_copper; do t=$(mktemp); rustc --edition 2021 -O --test -o "$t" tools/$s.rs; "$t"; done; exit; fi
if [ "$1" = width-tool ]; then shift; run_tool power_width "$@"; exit; fi

if [ "$1" = check ] || [ "$1" = power ] || [ "$1" = fill ]; then
  board=${2:-$PWD/hart_bms_hv.kicad_pcb}
  case "$board" in /*) ;; *) board="$CALLER/$board" ;; esac
  if [ "$1" = fill ]; then fill "$board"; elif [ "$1" = power ]; then run_tool power_path "$board" "${3:-0.2}"; else run_tool drc_check "$board" "${3:-B_NEG}"; fi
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
  # Thread count changes the result, so it is fixed. No wall-clock budgets: otherwise the result depends on machine load.
  RAYON_NUM_THREADS=24 VCAD_ROUTE_NO_DEADLINES=1 nice -n 10 "$VCAD" route hart_bms_hv.loon "$out/hart_bms_hv.kicad_pcb"
  run_tool drc_check "$out/hart_bms_hv.kicad_pcb" B_NEG   # set -e: a failing board is not installed
  fill "$out/hart_bms_hv.kicad_pcb"
  run_tool power_path "$out/hart_bms_hv.kicad_pcb" 0.2
  cp "$out/hart_bms_hv.kicad_pcb" "$out/hart_bms_hv.kicad_pro" .
  echo "ok: installed hart_bms_hv.kicad_pcb"
fi

"$VCAD" export hart_bms_hv.loon hart_bms_hv.kicad_sch
run_tool hand_copper --rules hart_bms_hv.loon > hart_bms_hv.kicad_dru  # KiCad reads it beside the board
echo "ok: exported hart_bms_hv.kicad_sch"
