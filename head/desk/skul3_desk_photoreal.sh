#!/usr/bin/env bash
set -euo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
WORK=/tmp/skul-desk-photoreal
mkdir -p "$WORK"

cat > "$WORK/Cargo.toml" <<EOF
[package]
name = "skul3-desk-photoreal"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "skul3-desk-photoreal"
path = "$HERE/skul3_desk_photoreal.rs"

[dependencies]
kosm-render = { path = "/home/cam/Developer/irys-main/crates/kosm-render" }
EOF

cp -n /tmp/skul-opt03-cad/Cargo.lock "$WORK/Cargo.lock" 2>/dev/null || true

export PATH="/home/cam/.cargo/bin:$PATH"
cd "$WORK"
W=${1:-1280}
H=${2:-760}
SPP=${3:-96}
cargo run --offline --release -- "$W" "$H" "$SPP"

ffmpeg -y -loglevel error \
  -f rawvideo -pix_fmt rgba -s "${W}x${H}" -i skul3-desk-photoreal.rgba \
  -frames:v 1 -pix_fmt rgb24 skul3-desk-photoreal.png

ls -lh skul3-desk-photoreal.png
