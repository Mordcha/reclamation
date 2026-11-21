# Reclamation

Windows-first notes for one land-reclamation project. The branch `spike/custom-core-r1` is a throwaway spike, not the product.

The spike puts all logic in a small Rust core. The record of truth is an append-only change log. SQLite is an index rebuilt from that log. Photos are JPEGs named by their SHA-256. Sync adds each device's own files to a WebDAV folder. Screens are plain HTML drawn by WebView2 on Windows and the system WebView on Android.

Results, commands, and pass/fail numbers are in [SPIKE-RESULTS.md](SPIKE-RESULTS.md).

```bash
cargo test -p reclamation-core
bash tools/build-windows.sh
bash tools/build-android.sh
```

Sideload builds, when produced, land in `dist/`. They are not store-signed.
