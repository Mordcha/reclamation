# Reclamation spike

Throwaway spike on `spike/custom-core-r1`. This is not the product.

The Rust core in `core/` keeps an append-only plain-text change log, rebuilds a SQLite index from it, stores JPEG photos by SHA-256, and syncs by adding files under a device's own prefix on a WebDAV folder. Screens are plain HTML in `ui/` (added with the shells). Windows uses WebView2. Android uses the system WebView. No Tauri, Capacitor, Electron, or Flutter.

```bash
cargo test -p reclamation-core
```

Numbers, pass/fail, and the sideload builds are in `SPIKE-RESULTS.md` once the spike run finishes.
