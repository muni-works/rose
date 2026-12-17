#!/bin/sh
# Route the nx-hat placement with vcad (pinned a5205cb). FAST=1 for one greedy pass.
set -e
cd "$(dirname "$0")/.."
VCAD=${VCAD:-vcad}
export VCAD_KICAD_SYMBOLS="$(pwd)/lib"
export VCAD_KICAD_FOOTPRINTS="$(pwd)/lib"
OUT=${OUT:-place/nx_hat_routed.kicad_pcb}
# continuous currents: module 5 V at 8 A (NX 40 W), VSYS 5 A, charger/PD 5 A, pack 10 A fuse
$VCAD route nx_hat.loon "$OUT" ${FAST:+--fast} --effort ${EFFORT:-1} \
  --current +5V_MOD=8 --current VSYS_OR=5 --current V12=5 --current VWIDE=2 --current VBUS_PD=5 --current VBUS_C=5 \
  --current CHG_VIN=5 --current CHG_IN=5 --current VSYS_CHG=6 --current BAT_P=8 --current BAT_RAW=8 --current BAT_N=8 \
  --current +5V=3 --current +3V3_M2=2.5 --current HAT_VBAT=2 --current DOCK_VBUS=2 \
  --priority PCIE_CLK_N --priority PCIE_CLK_P --priority HUB_UP_DP --priority HUB_UP_DN --priority USBC_DP --priority USBC_DN
