#!/usr/bin/env bash
# Render 4 eye options on Skul v3 shell (front + 3/4 views) with irys on mew.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=${WORK:-/tmp/skul-eye-options}
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$work"
cd "$work"

cat > Cargo.toml << EOF
[package]
name = "eye-options"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "eye-options"
path = "$here/eye_options.rs"

[dependencies]
kosm-render = { path = "${IRYS:-$HOME/Developer/irys-main}/crates/kosm-render" }
EOF

cargo run --offline --release -- 520 20

b=/usr/share/fonts/truetype/lato/Lato-Bold.ttf
r=/usr/share/fonts/truetype/lato/Lato-Regular.ttf
dark=0x15232c
txt(){ printf ",drawtext=fontfile=%s:fontsize=%s:fontcolor=%s:x=%s:y=%s:text='%s'" "$1" "$2" "$3" "$4" "$5" "$6"; }

cat f0.rgba f1.rgba f2.rgba f3.rgba q0.rgba q1.rgba q2.rgba q3.rgba \
  | ffmpeg -v error -y -f rawvideo -pix_fmt rgba -s 520x520 -i - \
  -vf "tile=4x2:padding=6:color=white" -frames:v 1 grid.png

# Grid is 2098 x 1046; pad header (175px) + footer (74px) -> 2098 x 1295
vf="pad=2098:1295:0:175:color=$dark"
vf+=$(txt "$b" 44 white 32 24 'Skul v3    /    Eye options on curved shell')
vf+=$(txt "$r" 22 0xb7cfd5 33 84 'Top row = front view     /     Bottom row = 3/4 view     /     all keep straight +X Ø8 stereo camera bores')

vf+=$(txt "$b" 23 0xffab96 32 132 '01   Current v3 (oblique X cone)')
vf+=$(txt "$b" 23 0x92d8ca 556 132 '02   Normal-aligned v2 (44 IPD, z88)')
vf+=$(txt "$b" 23 0x92d8ca 1082 132 '03   Glossy NEO / K1 domes (Ø18)')
vf+=$(txt "$b" 23 0x92d8ca 1608 132 '04   Normal-aligned v2 (48 IPD, z92)')

vf+=$(txt "$r" 18 0xb7cfd5 32 1244 '01 stretches into an oval crater on the curved cheek     /     02 & 04 align the Ø17 bezel chamfer to the local skin normal     /     03 uses proud dark domes')

ffmpeg -v error -y -i grid.png -vf "$vf" -frames:v 1 -pix_fmt rgb24 skul-eye-options.png
ls -lh skul-eye-options.png
