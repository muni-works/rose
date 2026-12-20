#!/bin/sh
# Route the nogn placement with vcad (pinned a5205cb). FAST=1 for one greedy pass.
set -e
cd "$(dirname "$0")/.."
VCAD=${VCAD:-vcad}
export VCAD_KICAD_SYMBOLS="$(pwd)/lib"
export VCAD_KICAD_FOOTPRINTS="$(pwd)/lib"
OUT=${OUT:-board/nogn_routed.kicad_pcb}
# continuous currents: module 5 V 8 A (40 W), V12 7.5 A, chuk 48 V 1.5 A, VWIDE 2 A, pack VBAT 5 A, USB-C PD 3 A
$VCAD route nogn.loon "$OUT" ${FAST:+--fast} --effort ${EFFORT:-1} \
  --current +5V_MOD=8 --current V12=7.5 --current VSYS_OR=6 --current VBAT=5 --current VWIDE=2 --current CHUK_48V=1.5 --current +1V2_LAN=1 \
  --current VBUS_PD=3 --current VBUS_C=3 --current CHG_VIN=2 --current PACK_CHG=2 --current +5V=3 --current +3V3_M2=2.5 \
  --priority PCIE_CLK_N --priority PCIE_CLK_P --priority HUB_UP_DP --priority HUB_UP_DN --priority USBC_DP --priority USBC_DN --priority LAN_USB_DP --priority LAN_USB_DN --priority T1_P --priority T1_N --priority COAXA --priority COAXB
