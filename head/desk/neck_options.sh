#!/usr/bin/env bash
# Run on mew. Rust + kosm-render/irys renders 4 RobStride-only 2-DoF neck options.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=${WORK:-/tmp/skul-neck-options}
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$work"
cd "$work"

printf '[package]\nname="neck_options"\nedition="2021"\nversion="0.1.0"\n[[bin]]\nname="neck_options"\npath="%s/neck_options.rs"\n[dependencies]\nkosm-render={path="%s/crates/kosm-render"}\n' "$here" "${IRYS:-$HOME/Developer/irys-main}" > Cargo.toml
cargo run --offline --release

b=/usr/share/fonts/truetype/lato/Lato-Bold.ttf
r=/usr/share/fonts/truetype/lato/Lato-Regular.ttf
dark=0x15232c
txt(){ printf ",drawtext=fontfile=%s:fontsize=%s:fontcolor=%s:x=%s:y=%s:text='%s'" "$1" "$2" "$3" "$4" "$5" "$6"; }
ff(){ ffmpeg -v error -y "$@"; }

cat opt0-r0.rgba opt1-r0.rgba opt2-r0.rgba opt3-r0.rgba | ff -f rawvideo -pix_fmt rgba -s 520x520 -i - -vf 'tile=4x1:padding=4:color=white' -frames:v 1 row0.png
cat opt0-r1.rgba opt1-r1.rgba opt2-r1.rgba opt3-r1.rgba | ff -f rawvideo -pix_fmt rgba -s 520x520 -i - -vf 'tile=4x1:padding=4:color=white' -frames:v 1 row1.png

# Each row is 4*520 + 3*4 = 2092 x 520
vf="pad=2092:1380:0:176:color=$dark,drawbox=x=0:y=696:w=2092:h=88:color=$dark:t=fill"
vf+=$(txt "$b" 46 white 34 24 'Skul v3    /    RobStride 2-DoF neck options')
vf+=$(txt "$r" 22 0xb7cfd5 36 86 'All options use RobStride EduLite 05 (Ø48×44/46)     /     Top = upright 3/4 silhouette     /     Bottom = mid-sagittal cutaway')

# Column headers (x = 34, 558, 1082, 1606)
vf+=$(txt "$b" 24 white 34 134 '01   Pan recessed in base')
vf+=$(txt "$b" 24 white 558 134 '02   Dual EduLite serial neck')
vf+=$(txt "$b" 24 white 1082 134 '03   Pan inside skull (repacked)')
vf+=$(txt "$b" 24 white 1606 134 '04   Base 2-DoF bevel diff')

# Middle band (metrics + trade-off per option)
vf+=$(txt "$b" 21 0x92d8ca 34 712 '~40 mm neck   /   base-mounted pan')
vf+=$(txt "$r" 18 white 34 744 'Unchanged cartridge. Pan sits in puck/torso.')

vf+=$(txt "$b" 21 0xffab96 558 712 '~83 mm neck   /   self-contained')
vf+=$(txt "$r" 18 white 558 744 'Shortest serial stack. Still visually long.')

vf+=$(txt "$b" 21 0x92d8ca 1082 712 '~46 mm neck   /   single tilt below')
vf+=$(txt "$r" 18 white 1082 744 'Horizontal stack above pan (pack + nogn).')

vf+=$(txt "$b" 21 0x92d8ca 1606 712 '~38 mm neck   /   zero head motor')
vf+=$(txt "$r" 18 white 1606 744 '2x EduLite in base. Bevel gears + wide collar.')

# Bottom legend
vf+=$(txt "$r" 20 0xb7cfd5 34 1326 'Graphite = EduLite 05 tilt     Blue = EduLite 05 pan     Orange = chuk (z=35)     Teal = nogn + cooler     Amber = smart pack     Brass = bevel gears')

ff -i row0.png -i row1.png -filter_complex "[0:v]pad=2092:608:0:0:color=$dark[r0];[r0][1:v]vstack=inputs=2,$vf" -frames:v 1 -pix_fmt rgb24 skul-neck-options.png
ls -lh skul-neck-options.png
