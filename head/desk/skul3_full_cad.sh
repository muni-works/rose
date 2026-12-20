#!/usr/bin/env bash
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
WORK=/tmp/skul-full-cad
mkdir -p "$WORK"

cat > "$WORK/Cargo.toml" <<EOF
[package]
name = "skul3-full-cad"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "skul3-full-cad"
path = "$HERE/skul3_full_cad.rs"

[dependencies]
kosm-render = { path = "/home/cam/Developer/irys-main/crates/kosm-render" }
EOF

cp -n /tmp/skul-opt03-cad/Cargo.lock "$WORK/Cargo.lock" 2>/dev/null || true

export PATH="/home/cam/.cargo/bin:$PATH"
cd "$WORK"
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
      drawtext=fontfile=$BOLD:text='01 Full-size exterior + 2-DoF RS00 neck (upright)':x=22:y=12:fontsize=18:fontcolor=#111c24,
      drawtext=fontfile=$REG:text='183 D x 154 W x 216 H mm / 64 IPD Opt 02 / mouth speaker / 4 crown mics':x=22:y=36:fontsize=13:fontcolor=#4a5d6c[v0];
    [1:v]pad=680:740:0:60:color=#eff3f6,
      drawtext=fontfile=$BOLD:text='02 Exploded Option A stack (crown-down view)':x=22:y=12:fontsize=18:fontcolor=#111c24,
      drawtext=fontfile=$REG:text='Ø40 mouth cup + XVF3800 Ø100 crown + 3S2P spine + flat plate':x=22:y=36:fontsize=13:fontcolor=#4a5d6c[v1];
    [2:v]pad=680:740:0:60:color=#eff3f6,
      drawtext=fontfile=$BOLD:text='03 Structural 3S2P cartridge spine':x=22:y=12:fontsize=18:fontcolor=#111c24,
      drawtext=fontfile=$REG:text='6 open-tab cradles, 14 AWG channels, BMS/RS00 pass-throughs':x=22:y=36:fontsize=13:fontcolor=#4a5d6c[v2];
    [3:v]pad=680:740:0:60:color=#eff3f6,
      drawtext=fontfile=$BOLD:text='04 Seated cutaway + 2x RS00 load path (crown-down)':x=22:y=12:fontsize=18:fontcolor=#111c24,
      drawtext=fontfile=$REG:text='Rose R32 pocket -> Ø60 chuk -> RS00 tilt -> RS00 yaw -> spine':x=22:y=36:fontsize=13:fontcolor=#4a5d6c[v3];
    [v0][v1]hstack=inputs=2[top];
    [v2][v3]hstack=inputs=2[bot];
    [top]pad=1360:760:0:0:color=#111c24[topp];
    [topp][bot]vstack=inputs=2[grid];
    [grid]pad=1360:1656:0:104:color=#111c24,
      drawtext=fontfile=$BOLD:text='Skul v3 Full-Size (1.7 m Humanoid)  /  Option A Workup':x=28:y=22:fontsize=28:fontcolor=#ffffff,
      drawtext=fontfile=$REG:text='3S2P 6x21700 (~100 Wh)  /  2x RS00 2-DoF neck  /  Ø40 mouth speaker  /  ReSpeaker XVF3800 crown array':x=28:y=62:fontsize=15:fontcolor=#b7c6d2,
      drawtext=fontfile=$REG:text='Datum  /  Neck axis x=+4.0 -> rose X=+8.0 (dX=+4.0)   Chuk z=-55 -> pocket Z=520.26 (dZ=+575.26)   ~115 mm speaker-mic AEC separation':x=28:y=1614:fontsize=14:fontcolor=#b7c6d2
  " \
  skul3-full-workup.png

rm -f skul3-full-option-a-stls.zip
zip -q skul3-full-option-a-stls.zip skul3-full-shell.stl skul3-full-spine.stl skul3-full-backplate.stl
ls -lh skul3-full-*.stl skul3-full-option-a-stls.zip skul3-full-workup.png
