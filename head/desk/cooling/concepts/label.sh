#!/bin/bash
cd /tmp/skul-loon/concept; PX=480; G=20; TOP=300; B=/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf; R=/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf; F=""; n=0
t(){ n=$((n+1)); printf '%s' "$6" > tx$n.txt; F="$F,drawtext=fontfile=$1:textfile=tx$n.txt:expansion=none:fontsize=$2:fontcolor=$3:x=$4:y=$5:line_spacing=7"; }
K=0x222222; M=0x555555
t $B 38 $K 20 22 "Mini head: today and three new ideas, each thought through as one system"
t $R 21 $M 20 76 "Same scale and same light. Rough forms to pick a direction, not parts. All figures are calculated or estimated, nothing is measured."
t $B 21 0x2670CD 20 112 "Blue: cool air in";  t $B 21 0xD04024 260 112 "Red: warm air out"
t $B 21 0xB87A00 510 112 "Yellow: the three safer battery cells, and where hot gas would leave if one ever failed"
X(){ echo $((G+$1*(PX+G))); }
t $B 28 $K $(X 0) 176 "Today";          t $R 20 $M $(X 0) 216 "Finished shell, openings came
afterwards"
t $B 28 $K $(X 1) 176 "1  Whale";       t $R 20 $M $(X 1) 216 "One calm skin. It breathes through
throat grooves and a blowhole"
t $B 28 $K $(X 2) 176 "2  Owl";         t $R 20 $M $(X 2) 216 "A face disc that stands clear of the
head, broad feathers at the back"
t $B 28 $K $(X 3) 176 "3  Hare";        t $R 20 $M $(X 3) 216 "Brow and cheekbone carry the form,
ears laid back"
r=0; for s in front side "three-quarter front" "three-quarter back" "on chest E, three-quarter (sketch)" "on chest E, front (sketch)"; do t $R 16 0x777777 30 $((TOP+r*(PX+8)+8)) "$s"; r=$((r+1)); done
Y=$((TOP+6*(PX+8)+12))
t $R 18 $K $(X 0) $Y "Air: the two round grilles are off
the table, so no arrows here.

Shell about 147 g.

Drawn for the old battery, which
stays out because its hot gas has
nowhere to go."
t $R 18 $K $(X 1) $Y "Borrowed: throat grooves (air in),
blowhole (warm air out, at the top
where it rises anyway), flipper (lies
over the cells, opens backwards).

Full power (41 W): up to 26 °C room,
18 if my air guesses are too kind.
Noise in a 25 °C room: 28 dB(A) at
full power, 24 at 36 W (or 35 / 31).

Shell about 164 g. Fewest parts:
front skin, back skin, two flippers.
Work: medium.

Fits the chest best, says rose."
t $R 18 $K $(X 2) $Y "Borrowed: face disc (its shadow line
is the air inlet), overlapping
feathers (warm air out, spread
wide), ear flap behind the disc
(over the cells, opens backwards).

Full power (41 W): up to 26 °C room,
19 if my air guesses are too kind.
Noise in a 25 °C room: 27 dB(A) at
full power, 23 at 36 W (or 35 / 31).

Shell about 180 g with the disc.
More parts: disc, two flaps, back in
rows. Work: more.

Possible with the chest, says rose."
t $R 18 $K $(X 3) $Y "Borrowed: hollow cheek (air in),
ears (warm air out below, hot gas
through the ear). Ears cool a real
hare; here they only shed 1 to 2 W.

Full power (41 W): up to 26 °C room,
17 if my air guesses are too kind.
Noise in a 25 °C room: 28 dB(A) at
full power, 24 at 36 W (or 36 / 32).

Shell about 190 g with the ears.
Most parts, ears must bend in a fall.
Work: most. Cells fit most tightly.

Doesn't fit the chest, says rose."
t $B 20 0xB32020 20 $((Y+468)) "SKETCH, DO NOT MAKE. No live cells in any head yet."
t $R 18 $M 20 $((Y+502)) "All three: neck mount, camera height and spacing, and crown microphones stay as today. Cameras sit up to 8 mm further back (owl) or 6 mm further forward (whale). Heads are 11 to 14 mm wider and about 10 mm
deeper than today, for the cells and a deeper cooler (fins 8 mm instead of 4). Weight about the same as today, near 1.1 kg. Gas openings: 17 to 19 cm² per side, planned need 14. The inner frame has to be redrawn."
./compose sheet.ppm; nice -n 15 ffmpeg -loglevel error -y -i sheet.ppm -vf "null$F" -frames:v 1 sheet.png
