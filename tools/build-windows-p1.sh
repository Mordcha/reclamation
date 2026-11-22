#!/usr/bin/env bash
# Cross-build the phase 1 Windows app from Linux.
# Output: dist/reclamation-windows-p1/  (copy the folder, double-click reclamation.exe)
# The PC needs the free Microsoft Edge WebView2 runtime. Windows 11 already has it.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
rustup target add x86_64-pc-windows-msvc
cargo xwin build -p reclamation-windows --release --target x86_64-pc-windows-msvc
OUT="$ROOT/dist/reclamation-windows-p1"
rm -rf "$OUT"
mkdir -p "$OUT/ui" "$OUT/data"
cp -f "$ROOT/target/x86_64-pc-windows-msvc/release/reclamation.exe" "$OUT/reclamation.exe"
cp -a "$ROOT/ui/." "$OUT/ui/"
cp -f "$ROOT/fixtures/usgs-topo-sample.mbtiles" "$OUT/map.mbtiles"
ls -lh "$OUT/reclamation.exe"
file "$OUT/reclamation.exe"
