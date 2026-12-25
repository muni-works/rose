#!/bin/zsh
# loon -> vcad -> renders + numbers. Needs loon2vcad and vcad-render (ecto/vcad; LOON2VCAD / VCAD_RENDER override).
cd ${0:A:h}; set -e
L=${LOON2VCAD:-loon2vcad}; R=${VCAD_RENDER:-vcad-render}; P=${GRIPPER_POSE:-$HOME/Developer/muni-master-plan/hardware/gripper/pose.py}
T=$(mktemp -d)
for a in rs00 el05; do python3 gen_chuk.py --arm $a --tool --locked > chuk_$a.loon; python3 gen_chuk.py --arm $a > $T/arm_$a.loon
  $L $T/arm_$a.loon > $T/arm_$a.vcad; $R $T/arm_$a.vcad --view orbit:200,-89 --size 900 -o chuk_arm_${a}_face.png 2>/dev/null; done
$L chuk_rs00.loon > $T/l.vcad; $R $T/l.vcad --view orbit:215,-35 --size 1000 -o chuk_rs00_locked_iso.png 2>/dev/null
python3 gen_chuk.py --arm rs00 --tool > $T/o.loon; $L $T/o.loon > $T/o.vcad; $R $T/o.vcad --view orbit:215,-30 --size 900 -o chuk_rs00_open_iso.png 2>/dev/null
python3 gen_chuk.py --arm rs00 --only chuk_ring,plunger_0,plunger_1,plunger_2 > $T/r.loon; $L $T/r.loon > $T/r.vcad; $R $T/r.vcad --view orbit:300,-60 --size 1000 -o chuk_ring_lugs.png 2>/dev/null
python3 ../../full/hand/gen_gryp.py --open 100 > ../../full/hand/gryp.loon; $L ../../full/hand/gryp.loon > $T/g.vcad
python3 $P $T/g.vcad $T/go.vcad 100; $R $T/go.vcad --azimuth 215 --elevation 25 --size 1200 -o gryp_iso_open.png 2>/dev/null
STRIP=1 python3 $P $T/g.vcad $T/gs.vcad 100
$R $T/gs.vcad --view front --section y=0 --size 1200 --labels -o gryp_section.png 2>/dev/null
$R $T/gs.vcad --view side --section x=0 --size 1200 --labels -o gryp_drive_section.png 2>/dev/null

for p in mini:el05:64 lymb:rs00:72 pro:rs00:84; do n=${p%%:*}; r=${p#*:}; a=${r%%:*}; d=${r#*:}
  python3 gen_chuk.py --arm $a --tool --locked --knub $d > knub_$n.loon; $L knub_$n.loon > $T/k.vcad
  # the ball's dense mesh can stall vcad-render for hours (outline pass, one core): opt in, capped at 5 min
  [[ -n $KNUB_RENDER ]] && { timeout 300 $R $T/k.vcad --view orbit:215,-20 --size 900 -o knub_${n}_iso.png 2>/dev/null || echo "knub_$n render skipped (timeout)"; }; done
python3 ../../shared/hand/numbers.py > ../../shared/hand/numbers.txt
# chuk v3 (lens mount, proposed): loon always, renders slow (~5-15 min) so opt in with CHUK3_RENDER=1
python3 ../../shared/hand/gen_chuk3.py --tool --locked > chuk3_rs00.loon; python3 ../../shared/hand/gen_chuk3.py --arm el05 --tool --locked > chuk3_el05.loon
[[ -n $CHUK3_RENDER ]] && { $L chuk3_rs00.loon > $T/c3.vcad; timeout 900 $R $T/c3.vcad --view orbit:215,-35 --size 800 -o chuk3_rs00_locked_iso.png 2>/dev/null; }
