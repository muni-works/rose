#!/bin/sh
# panel power, protection board and module tray: loon -> KiCad schematic via vcad (no Python).
set -e
cd "$(dirname "$0")"
VCAD=${VCAD:-/home/cam/fanout/target/release/vcad}
KICAD_SYMS=${KICAD_SYMS:-/home/cam/fanout/kicad-symbols}
KICAD_FPS=${KICAD_FPS:-/home/cam/fanout/kicad-footprints}

# vcad takes one dir each for symbols and footprints: stage standard and local libs together
STAGE=$(mktemp -d)
trap 'rm -rf "$STAGE"' EXIT
mkdir "$STAGE/syms" "$STAGE/fps"
ln -s "$KICAD_SYMS"/*.kicad_sym "$(pwd)"/lib/*.kicad_sym "$STAGE/syms"/
ln -s "$KICAD_FPS"/*.pretty "$(pwd)/panel_power.pretty" "$STAGE/fps"/
export VCAD_KICAD_SYMBOLS="$STAGE/syms"
export VCAD_KICAD_FOOTPRINTS="$STAGE/fps"

"$VCAD" export panel_power.loon panel_power.kicad_sch
"$VCAD" export module_tray.loon module_tray.kicad_sch

if [ -n "${KICAD_CLI:-}" ] && [ -x "$KICAD_CLI" ]; then
  "$KICAD_CLI" sch erc --severity-error --exit-code-violations -o erc.rpt panel_power.kicad_sch
  "$KICAD_CLI" sch erc --severity-error --exit-code-violations -o erc_tray.rpt module_tray.kicad_sch
fi
echo ok
