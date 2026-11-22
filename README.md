# Reclamation

Windows laptop app for one person's land projects. Phase 1 reads and writes real projects on this computer. The look is Face v1 (Roomy tiles, Paper).

The change log on disk is the record of truth. SQLite is an index rebuilt from that log when the app opens, and it is never synced. Photos are JPEGs named by their SHA-256. Screens are the locked HTML and CSS, drawn by WebView2.

Sync to the storage box is not set up in this phase. The sync engine remains in the core for later.

```bash
cargo test -p reclamation-core
bash tools/build-windows-p1.sh
```

`dist/reclamation-windows-p1/` is the folder to copy onto a PC. Unzip it and double-click `reclamation.exe`. Windows 11 already includes the WebView2 runtime. The build is not store-signed.
