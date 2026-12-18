#!/bin/sh
# Route nerv (120x75, 6 layers) with vcad. FAST=1 for one greedy pass. Writes place/nerv_routed.kicad_pcb.
# Currents are continuous (VALUES.md): pack path 32 A, bus 40 A, each port 10 A (firmware limit), PoE ~1.8 A.
set -e
cd "$(dirname "$0")/.."
VCAD=${VCAD:-vcad}
export VCAD_KICAD_FOOTPRINTS="$(pwd)"
export VCAD_KICAD_SYMBOLS="$(pwd)/lib"
OUT=${OUT:-place/nerv_routed.kicad_pcb}
P=""; for n in 1 2 3 4; do P="$P --current P${n}_OUT=10 --current P${n}_SRC=10 --current P${n}_SH=10"; done; P="$P --current P5_OUT=2.5 --current P5_SRC=2.5 --current P5_SH=2.5"   # neck: GH-10, 2.5 A trip
$VCAD route nerv.loon "$OUT" ${FAST:+--fast} ${EXPLAIN:+--explain-pours} --effort ${EFFORT:-1} \
  --current VIN_RAW=32 --current VIN_F=32 --current VIN=32 --current VBUS48=40 --current +5V=2 $P \
  --priority T1_P --priority T1_N --priority PHY_TRDP --priority PHY_TRDM --priority T1_DP --priority T1_DM --priority ETH_REFCLK --priority USB_DP --priority USB_DM \
  --priority P1_SNP --priority P2_SNP --priority P3_SNP --priority P4_SNP --priority P5_SNP \
  --priority P1_SNN --priority P2_SNN --priority P3_SNN --priority P4_SNN --priority P5_SNN --priority HS_SNP --priority HS_SNN
