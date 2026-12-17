source /private/tmp/claude-501/s/808380343955/scratchpad/thr/h2/env.sh
cd /Users/cam/Developer/rose-nerv-review/electronics/nx-hat/place
B=hand/board/nx_hat_hand.kicad_pcb
L() { echo "== $*" | cut -c1-90; $PY hand/lay.py $B "$@" $DRY 2>/dev/null | grep -v leak; }
L CHG_SW1 W=0.12 B 89.6,31.99 89.6,33.0 W=0.25 B 89.6,33.0 89.6,34.0 89.52,34.6
L CHG_BT1 W=0.12 B 90.4,31.99 90.4,33.0 W=0.25 B 90.4,33.0 90.4,34.0 90.48,34.6
L CHG_REGN W=0.12 B 91.2,31.99 91.2,33.0 W=0.2 B 91.2,33.0 91.2,34.3 91.7,34.83
L CHG_REGN W=0.15 B 91.2,33.3 V F 91.2,33.3 91.39,33.9
L CHG_HD1 W=0.12 B 90.0,31.99 90.0,32.5 V
L CHG_LD1 W=0.12 B 90.8,31.99 90.8,32.5 V
L CHG_LD1 W=0.12 In3 90.8,32.5 90.5,32.95 89.4,32.95 89.0,32.55 89.0,31.8
