#!/bin/sh
# Route the v0.3 placement study with vcad (pinned a5205cb). FAST=1 for one greedy pass.
set -e
cd "$(dirname "$0")/.."
VCAD=${VCAD:-vcad}
export VCAD_KICAD_FOOTPRINTS="$(pwd):$(cd .. && pwd):$(cd ../../brand && pwd)"
export VCAD_KICAD_SYMBOLS="$(pwd)/lib"
OUT=${OUT:-place/nerv_routed.kicad_pcb}
# continuous currents (peaks are the breaker's job): 15 A bus, brake 15 A rms
$VCAD route ${LOON:-nerv.loon} "$OUT" ${FAST:+--fast} --effort ${EFFORT:-1} \
  --current VIN_IN=15 --current VIN=15 --current VIN_S=15 --current VBUS=15 --current BRK_R=15 \
  --current PD_VBUS=5 --current VSERVO=5 --current VHAT=1.5 --current +5V=1 \
  --priority SNS_P --priority SNS_N --priority HS_G --priority HS_PU --priority BRK_G --priority USB_UDP --priority USB_UDM \
  --priority ISO_DP --priority ISO_DM --priority ETH_TXP --priority ETH_TXN --priority ETH_RXP --priority ETH_RXN
