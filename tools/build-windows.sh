#!/usr/bin/env bash
# Cross-build the Windows WebView2 shell from Linux.
# Produces dist/reclamation-windows/ for the owner to copy onto a PC.
# The PC needs the free Microsoft Edge WebView2 runtime (already on Windows 11).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
rustup target add x86_64-pc-windows-msvc
cargo xwin build -p reclamation-windows --release --target x86_64-pc-windows-msvc
OUT="$ROOT/dist/reclamation-windows"
rm -rf "$OUT"
mkdir -p "$OUT/ui" "$OUT/data"
cp -f "$ROOT/target/x86_64-pc-windows-msvc/release/reclamation.exe" "$OUT/reclamation.exe"
cp -f "$ROOT/ui/index.html" "$ROOT/ui/app.css" "$ROOT/ui/app.js" "$OUT/ui/"
cp -f "$ROOT/fixtures/usgs-topo-sample.mbtiles" "$OUT/map.mbtiles"
ls -lh "$OUT/reclamation.exe"
file "$OUT/reclamation.exe"
