source /private/tmp/claude-501/s/808380343955/scratchpad/thr/h2/env.sh
cd /Users/cam/Developer/rose-nerv-review/electronics/nx-hat/place
B=hand/board/nx_hat_hand.kicad_pcb
T() { n=$1; w=$2; shift 2; for p in "$@"; do for ly in In3 In2; do q=${p//@/$ly}; r=$($PY hand/lay.py $B $n W=$w $q --dry 2>/dev/null | grep -v leak | head -1); if [ "$r" != CONFLICT ]; then [ -z "$DRY" ] && $PY hand/lay.py $B $n W=$w $q 2>/dev/null >/dev/null; echo "ok  $n $ly: $p" | cut -c1-80; return; fi; done; done; echo "XX  $n"; for ly in In3 In2; do q=${1//@/$ly}; $PY hand/lay.py $B $n W=$w $q --dry 2>/dev/null | grep -v leak | sed -n 2,4p | cut -c1-120; done; }
