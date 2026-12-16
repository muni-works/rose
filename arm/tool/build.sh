#!/bin/zsh
# loon -> vcad -> renders + numbers. Needs loon2vcad and vcad-render (ecto/vcad; LOON2VCAD / VCAD_RENDER override).
cd ${0:A:h}; set -e
L=${LOON2VCAD:-loon2vcad}; R=${VCAD_RENDER:-vcad-render}; P=${GRIPPER_POSE:-$HOME/Developer/muni-master-plan/hardware/gripper/pose.py}
T=$(mktemp -d)
for a in rs00 el05; do python3 gen_knub.py --arm $a --tool --locked > knub_$a.loon; python3 gen_knub.py --arm $a > $T/arm_$a.loon
  $L $T/arm_$a.loon > $T/arm_$a.vcad; $R $T/arm_$a.vcad --view orbit:200,-89 --size 900 -o knub_arm_${a}_face.png 2>/dev/null; done
$L knub_rs00.loon > $T/l.vcad; $R $T/l.vcad --view orbit:215,-35 --size 1000 -o knub_rs00_locked_iso.png 2>/dev/null
python3 gen_knub.py --arm rs00 --tool > $T/o.loon; $L $T/o.loon > $T/o.vcad; $R $T/o.vcad --view orbit:215,-30 --size 900 -o knub_rs00_open_iso.png 2>/dev/null
python3 gen_gryp.py --open 100 > gryp.loon; $L gryp.loon > $T/g.vcad
python3 $P $T/g.vcad $T/go.vcad 100; $R $T/go.vcad --azimuth 215 --elevation 25 --size 1200 -o gryp_iso_open.png 2>/dev/null
STRIP=1 python3 $P $T/g.vcad $T/gs.vcad 100
$R $T/gs.vcad --view front --section y=0 --size 1200 --labels -o gryp_section.png 2>/dev/null
$R $T/gs.vcad --view side --section x=0 --size 1200 --labels -o gryp_drive_section.png 2>/dev/null
python3 numbers.py > numbers.txt
