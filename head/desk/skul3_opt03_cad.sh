#!/usr/bin/env bash
# Build Desk Skul v3 Option A CAD STLs + 3MF + 4-panel irys engineering sheet on mew.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=${WORK:-/tmp/skul-opt03-cad}
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$work"
cd "$work"

cat > Cargo.toml << EOF
[package]
name = "skul3-opt03-cad"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "skul3-opt03-cad"
path = "$here/skul3_opt03_cad.rs"

[dependencies]
kosm-render = { path = "${IRYS:-$HOME/Developer/irys-main}/crates/kosm-render" }
EOF

cargo test --offline --release -- --nocapture
cargo run --offline --release -- 680 16

BOLD=/usr/share/fonts/truetype/lato/Lato-Bold.ttf
REG=/usr/share/fonts/truetype/lato/Lato-Regular.ttf

ffmpeg -y -loglevel error \
  -f rawvideo -pix_fmt rgba -s 680x680 -i p0.rgba \
  -f rawvideo -pix_fmt rgba -s 680x680 -i p1.rgba \
  -f rawvideo -pix_fmt rgba -s 680x680 -i p2.rgba \
  -f rawvideo -pix_fmt rgba -s 680x680 -i p3.rgba \
  -filter_complex "
    [0:v]pad=680:740:0:60:color=#eff3f6,
      drawtext=fontfile=$BOLD:text='01 Desk exterior + 2-DoF RS00 neck (upright)':x=22:y=12:fontsize=18:fontcolor=#111c24,
      drawtext=fontfile=$REG:text='126 D x 106 W x 149 H mm / 44 IPD Opt 02 / mouth speaker / 4 crown mics':x=22:y=36:fontsize=13:fontcolor=#4a5d6c[v0];
    [1:v]pad=680:740:0:60:color=#eff3f6,
      drawtext=fontfile=$BOLD:text='02 Exploded Option A stack (crown-down view)':x=22:y=12:fontsize=18:fontcolor=#111c24,
      drawtext=fontfile=$REG:text='Visaton K 28 mouth cup + Ø48 4-mic crown + 3S1P spine + flat plate':x=22:y=36:fontsize=13:fontcolor=#4a5d6c[v1];
    [2:v]pad=680:740:0:60:color=#eff3f6,
      drawtext=fontfile=$BOLD:text='03 Structural 3S1P cartridge spine':x=22:y=12:fontsize=18:fontcolor=#111c24,
      drawtext=fontfile=$REG:text='Open-tab 21700 cradles, 16 AWG wire channels, BMS/RS00 pass-throughs':x=22:y=36:fontsize=13:fontcolor=#4a5d6c[v2];
    [3:v]pad=680:740:0:60:color=#eff3f6,
      drawtext=fontfile=$BOLD:text='04 Seated cutaway + 2x RS00 load path (crown-down)':x=22:y=12:fontsize=18:fontcolor=#111c24,
      drawtext=fontfile=$REG:text='Dock chuk -> RS00 tilt -> RS00 yaw -> spine -> 4x wall-anchored M3':x=22:y=36:fontsize=13:fontcolor=#4a5d6c[v3];
    [v0][v1]hstack=inputs=2[top];
    [v2][v3]hstack=inputs=2[bot];
    [top]pad=1360:760:0:0:color=#111c24[topp];
    [topp][bot]vstack=inputs=2[grid];
    [grid]pad=1360:1656:0:104:color=#111c24,
      drawtext=fontfile=$BOLD:text='Skul v3 Desk (1.0x)  /  Option A Workup':x=28:y=22:fontsize=28:fontcolor=#ffffff,
      drawtext=fontfile=$REG:text='3S1P 3x21700 (~50 Wh)  /  2x RS00 2-DoF neck  /  Visaton K 28 mouth speaker  /  Ø48 4-mic crown array':x=28:y=62:fontsize=15:fontcolor=#b7c6d2,
      drawtext=fontfile=$REG:text='Acoustic isolation  /  Single mouth speaker (z=53) + 4x crown mic ports (z=130)  /  ~75 mm separation for AEC  /  Single P1S plate':x=28:y=1614:fontsize=14:fontcolor=#b7c6d2
  " \
  skul-opt03-connections.png

rm -f skul3-option-a-stls.zip
zip -q skul3-option-a-stls.zip skul3-shell.stl skul3-spine.stl skul3-backplate.stl

rustc --edition 2021 -O "$here/make_3mf.rs" -o "$work/make_3mf"
"$work/make_3mf"

ls -lh skul3-shell.stl skul3-spine.stl skul3-backplate.stl skul3-option-a-stls.zip skul3-option-a.3mf skul-opt03-connections.png
