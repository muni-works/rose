#!/usr/bin/env bash
# Run on mew. Renders 3 internal layouts inside unchanged skul v3 with original short neck + internal yaw.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=${WORK:-/tmp/skul-internal-layouts}
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$work"
cd "$work"

printf '[package]\nname="internal_layouts"\nedition="2021"\nversion="0.1.0"\n[[bin]]\nname="internal_layouts"\npath="%s/internal_layouts.rs"\n[dependencies]\nkosm-render={path="%s/crates/kosm-render"}\n' "$here" "${IRYS:-$HOME/Developer/irys-main}" > Cargo.toml
cargo run --offline --release

b=/usr/share/fonts/truetype/lato/Lato-Bold.ttf
r=/usr/share/fonts/truetype/lato/Lato-Regular.ttf
dark=0x15232c
txt(){ printf ",drawtext=fontfile=%s:fontsize=%s:fontcolor=%s:x=%s:y=%s:text='%s'" "$1" "$2" "$3" "$4" "$5" "$6"; }
ff(){ ffmpeg -v error -y "$@"; }

cat lay0-r0.rgba lay1-r0.rgba lay2-r0.rgba | ff -f rawvideo -pix_fmt rgba -s 560x560 -i - -vf 'tile=3x1:padding=4:color=white' -frames:v 1 row0.png
cat lay0-r1.rgba lay1-r1.rgba lay2-r1.rgba | ff -f rawvideo -pix_fmt rgba -s 560x560 -i - -vf 'tile=3x1:padding=4:color=white' -frames:v 1 row1.png

# 3*560 + 2*4 = 1688
vf="pad=1688:1460:0:176:color=$dark,drawbox=x=0:y=736:w=1688:h=88:color=$dark:t=fill"
vf+=$(txt "$b" 44 white 34 24 'Skul v3    /    Internal layouts (original short neck)')
vf+=$(txt "$r" 21 0xb7cfd5 36 84 'Unchanged ~40 mm neck + internal RobStride yaw     /     Top = side cutaway     /     Bottom = crown-down view')

# Columns: 34, 598, 1162
vf+=$(txt "$b" 23 white 34 132 '01   Pancake stack (EduLite 05 yaw)')
vf+=$(txt "$b" 23 white 598 132 '02   Occiput L-stack (RS00 yaw)')
vf+=$(txt "$b" 23 white 1162 132 '03   Split 3×21700 + occiput nogn')

vf+=$(txt "$b" 20 0x92d8ca 34 752 'Zero part changes   /   +0.3 to +2.7 mm')
vf+=$(txt "$r" 17 white 34 784 'Rigid pack + nogn flat above EduLite 05 yaw.')

vf+=$(txt "$b" 20 0x92d8ca 598 752 'Works with RS00   /   low rear CG')
vf+=$(txt "$r" 17 white 598 784 'Pack vertical behind yaw (-0.16 mm jaw corner).')

vf+=$(txt "$b" 20 0x92d8ca 1162 752 'Huge +4 to +7 mm margin   /   RS00')
vf+=$(txt "$r" 17 white 1162 784 'nogn vertical in occiput; 3 cells wrap yaw.')

vf+=$(txt "$r" 19 0xb7cfd5 34 1404 'Blue = internal yaw (EduLite 05 or RS00)     Graphite = EduLite 05 tilt     Orange = chuk     Teal = nogn + cooler     Amber = 3×21700 pack')

ff -i row0.png -i row1.png -filter_complex "[0:v]pad=1688:648:0:0:color=$dark[r0];[r0][1:v]vstack=inputs=2,$vf" -frames:v 1 -pix_fmt rgb24 skul-internal-layouts.png
ls -lh skul-internal-layouts.png
