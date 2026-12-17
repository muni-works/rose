#!/bin/sh
# vj.sh NET W LA ax,ay LB bx,by [r]: one via near a (from free.py), stub on LA from a, stub on LB to b. Hand tool: one connection, my pick.
KP=$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3|head -1)
n=$1 w=$2 la=$3 a=$4 lb=$5 b=$6 r=${7:-1.5}
for s in $("$KP" ../hand/free.py nerv.kicad_pcb "$n" $(echo $a | tr , ' ') $r 2>/dev/null | grep -v -e swig -e assert -e Debug | grep "stub:" | awk '{print $1}' | head -8); do
  o=$(sh ../hand/l.sh "$n" "$w" "$la" "$a" "$s" V "$s" "$lb" "$s" "$b" --dry 2>&1)
  case "$o" in *clear*) sh ../hand/l.sh "$n" "$w" "$la" "$a" "$s" V "$s" "$lb" "$s" "$b"; exit 0;; esac
done
echo "no via site for $n"
