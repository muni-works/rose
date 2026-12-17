#!/bin/sh
# v.sh NET [win] : render look PNG for NET from hr/ board + drc.json
KP=$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3|head -1)
"$KP" "$(dirname $0)/look.py" nerv.kicad_pcb drc.json "$1" win=${2:-0} 2>/dev/null | grep -v -e swig -e assert -e Debug
f=look_$(echo "$1"|sed 's/+/P/g;s#/#_#g'); rsvg-convert -o $f.png $f.svg && echo $f.png
