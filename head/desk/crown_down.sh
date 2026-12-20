#!/usr/bin/env bash
# Run on mew. Rust and irys own geometry, path checks and rendering. ffmpeg labels/encodes.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=${WORK:-$(mktemp -d /tmp/skul-cut.XXXXXX)}
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$work/final"
cd "$work"
echo "Study directory: $PWD"
if [[ ${1:-} != --compose ]]; then
  printf '[package]\nname="crown"\nedition="2021"\nversion="0.1.0"\n[[bin]]\nname="crown"\npath="%s/crown_down.rs"\n[dependencies]\nkosm-render={path="%s/crates/kosm-render"}\n' "$here" "${IRYS:-$HOME/Developer/irys-main}" > Cargo.toml
  cargo test --offline --release
  cargo run --offline --release -- study
  (cd final && ../target/release/crown 600 8)
fi
b=/usr/share/fonts/truetype/lato/Lato-Bold.ttf
r=/usr/share/fonts/truetype/lato/Lato-Regular.ttf
dark=0x15232c
txt(){ printf ",drawtext=fontfile=%s:fontsize=%s:fontcolor=%s:x=%s:y=%s:text='%s'" "$1" "$2" "$3" "$4" "$5" "$6"; }
ff(){ ffmpeg -v error -y "$@"; }
vf="pad=1200:840:0:112:color=$dark,drawbox=x=599:y=112:w=2:h=600:c=white:t=fill"
vf+=$(txt "$b" 21 0x92d8ca 32 17 'SKUL   /   V3      +      CROWN-DOWN ASSEMBLY')
vf+=$(txt "$r" 19 white 888 17 'ENVELOPE STUDY    /    mm')
vf+=$(txt "$b" 18 0x354952 24 132 'RIGHT CUTAWAY')
vf+=$(txt "$b" 18 0x354952 625 132 'NECK OPENING')
vf+=":enable='not(between(n,55,98))'"
vf+=$(txt "$b" 18 0x354952 625 132 'LEFT CUTAWAY')
vf+=":enable='between(n,55,98)'"
stage(){
 local range=":enable='between(n,$1,$2)'"
 vf+=$(txt "$b" 34 white 30 54 "$3");vf+="$range"
 vf+=$(txt "$b" 25 white 30 733 "$4");vf+="$range"
 vf+=$(txt "$r" 21 0xbed0d8 30 778 "$5");vf+="$range"
}
stage 0 28 '01    Insert the first eye' 'Move 126 mm toward the crown, then 30.5 mm toward the face.' 'Blue   /   10 × 16 × 16 mm camera proxy. The shell stays fixed throughout assembly.'
stage 29 54 '02    Seat the second eye' 'Repeat on the opposite side, 44 mm across from the first camera.' 'Minimum modeled shell clearance is 0.99 mm. Lens mounts and coax are not included.'
stage 55 98 '03    Lower the Option 03 cartridge' 'Move the 3x21700 arc, occiput nogn, RS00 yaw and saddle by 134 mm.' 'Teal   /   occiput nogn      Amber   /   3x21700 arc      Blue   /   RS00 yaw      Orange   /   chuk'
stage 99 131 '04    Dock the short tilt neck' 'Advance 44 mm to seat the EduLite 05 tilt neck onto the chuk plate.' 'Graphite   /   EduLite 05 tilt (~40 mm neck)      Internal RS00 yaw      Zero internal conflict'
vf+=",drawbox=x=0:y=835:w=1200:h=5:color=0x41535e:t=fill,fps=30,format=yuv420p"
for v in 0 1; do for i in {000..131}; do [[ $(wc -c < "final/v$v-$i.rgba") == 1440000 ]] || exit 1; done; done
ff -f rawvideo -pix_fmt rgba -s 600x600 -framerate 8 -i <(cat final/v0-{000..131}.rgba) -f rawvideo -pix_fmt rgba -s 600x600 -framerate 8 -i <(cat final/v1-{000..131}.rgba) -filter_complex "[0:v][1:v]hstack=inputs=2,$vf" -frames:v 495 -c:v libx264 -crf 15 -movflags +faststart skul-crown-down.mp4
cat plan-{0,1,2}.rgb | ff -f rawvideo -pix_fmt rgb24 -s 600x520 -i - -vf 'tile=3x1:padding=4:color=white' -frames:v 1 plans.png
cat final/v0-074.rgba final/v1-074.rgba final/v0-125.rgba | ff -f rawvideo -pix_fmt rgba -s 600x600 -i - -vf 'tile=3x1:padding=4:color=white' -frames:v 1 stages.png
vf="pad=1808:1610:0:196:color=$dark,drawbox=x=0:y=716:w=1808:h=120:color=$dark:t=fill"
vf+=$(txt "$b" 50 white 35 28 'Skul v3    /    Crown-down assembly (Option 03)')
vf+=$(txt "$r" 24 0xb7cfd5 36 100 'Top views (01-02) and side elevation (03) in head coordinates     +X toward face, right     /     10 mm grid')
vf+=$(txt "$b" 26 white 36 151 '01    Ø63 reference opening')
vf+=$(txt "$b" 26 white 640 151 '02    95.4 × 92.2 shaped opening')
vf+=$(txt "$b" 26 white 1244 151 '03    Option 03 (side elevation)')
vf+=$(txt "$b" 24 0xffab96 36 739 'Blocked   /   straight insertion')
vf+=$(txt "$r" 20 white 36 782 'Occiput nogn and cheek 21700 cells cross the rim.')
vf+=$(txt "$b" 24 0x92d8ca 640 739 'Clear   /   axial translation')
vf+=$(txt "$r" 20 white 640 782 'Dashed ring = chuk plate. Saddle margin 0.85 mm.')
vf+=$(txt "$b" 24 0x92d8ca 1244 739 'Clear   /   short neck + internal yaw')
vf+=$(txt "$r" 20 white 1244 782 'RS00 yaw inside skull, EduLite 05 tilt neck. Zero clash.')
vf+=$(txt "$b" 26 white 36 1460 'Right cutaway   /   RS00 + 3x21700')
vf+=$(txt "$b" 26 white 640 1460 'Left cutaway   /   occiput nogn')
vf+=$(txt "$b" 26 white 1244 1460 'Short tilt neck seated   /   Option 03')
vf+=$(txt "$r" 23 0xb7cfd5 36 1526 'Nominal envelopes only. The views show the same cartridge from opposite sides. Fasteners, cable bends, lock travel and print tolerances are not checked.')
ff -i plans.png -i stages.png -filter_complex "[0:v]pad=1808:640:0:0:color=$dark[p];[p][1:v]vstack=inputs=2,$vf" -frames:v 1 -pix_fmt rgb24 skul-crown-down.png
