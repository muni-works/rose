#!/bin/sh
cd /tmp/a3tools/pw; . ./env.sh; cp /tmp/rose_pwr/electronics/nerv/nerv.pretty/*.kicad_mod /tmp/a3tools/kilib/footprints/nerv.pretty/; python3 place5.py && nice -n 10 $VCAD export /tmp/rose_pwr/electronics/nerv/nerv.loon lx/n.vcad 2>&1 | grep -iE 'err|panic'; ./go.sh 2>&1 | grep -vE 'solder_mask|parts gone'
