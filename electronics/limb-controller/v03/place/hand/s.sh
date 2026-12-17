#!/bin/sh
KP=$(ls /Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3|head -1)
"$KP" "$(dirname $0)/spot.py" nerv.kicad_pcb "$@" 2>/dev/null | grep -v -e swig -e assert -e Debug
