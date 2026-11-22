# Spike results: custom core, round 1

Throwaway spike. Not the product. Branch `spike/custom-core-r1`.

The attached redesign brief stops at section 7 and recommends keeping Tauri. This spike follows the approved custom architecture instead: a small Rust core, an append-only plain-text change log, a SQLite index rebuilt from that log, JPEG photos named by SHA-256, WebDAV sync that only adds each device's own files, and two tiny shells (WebView2 on Windows, the system WebView on Android). No Tauri, Capacitor, Electron, or Flutter. Leaflet was not used.

## Pass / fail

| # | Check | Result | Numbers |
| --- | --- | --- | --- |
| 1 | Core builds for Windows x86_64 and Android arm64 from Linux, and runs on Android with the shell calling it | **Pass, with one limit** | Windows exe 2.6 MB. Android libraries 3.4 MB each (arm64-v8a and x86_64). On an Android 14 emulator the shell's first native call returned `spike-r1`. The arm64 library was not executed here: this host's emulator refuses an arm64 system image. |
| 2 | Change log, SQLite rebuild, photo-by-hash, survive restart | **Pass** | Rebuilding 1,000 events took **25 ms** on the Linux host. On the emulator, reopening 2,014 events took **32 ms**. A force-stop kept the project note and the photo file. |
| 3 | Camera photo via the Android system camera intent, survives restart | **Pass** (emulator) | System camera `com.android.camera2`. Saved **75,705** bytes as `479fb3ac3b4fb83571bbcf649625a31cd9a0b35896651f3ad57a6b819a08d54f.jpg`. After force-stop the file was still 75,705 bytes and the snapshot listed 501 photos. |
| 4 | 500 thumbnails scroll in the Android system WebView | **Pass** (emulator) | Seeded in **5,483 ms**. During a 1.6 s scroll: **54** frames, p50 **16.67 ms**, p95 **16.67 ms**, max **550 ms**, **2** frames over 32 ms. Pass bar was p95 ≤ 32 ms. |
| 5 | Offline map pin from a local MBTiles file | **Pass** | 27 public-domain USGS topo JPEGs, file **843,776** bytes. Emulator drew **4** tiles, **0** missing, zoom 12, pin 39.32, -110.02. `leaflet: false`. |
| 6 | Two devices converge through a local WebDAV server | **Pass** | **24 / 24** random trials, including conflicting edits and skewed clocks. **117** uploads, **0** deletes. About **90 s** for the whole property test. |
| 7 | Sun test: main text ≥ 7:1, tap targets ≥ 48 px | **Pass** | Emulator measured minimum contrast **8.26:1** and minimum tap size **48 px**. |

## Windows hand-test round 2

The owner ran the first `reclamation.exe` on a Windows 11 PC. The window came up about 115 by 230 pixels in the top-left corner, a console window stayed open behind it, and the clipped page was hard to click through. Wi-Fi off did not change the map, which is expected because the tiles are already on the computer.

What changed:

- The window opens at **1280×800** when the screen is 96 DPI, scaled up on a sharper screen, shrunk if that would be bigger than the work area, and centered. It stays resizable, with a minimum of 640×480 at 96 DPI.
- The program manifest says **PerMonitorV2**, and startup also calls `SetProcessDpiAwarenessContext`. On a size or DPI change the WebView2 control is set to the full client rectangle.
- The release exe is a **GUI** program. There is no black console. Startup notes go to `data/shell.log` next to the exe.
- The test screen has **Home**, **Photos**, **Map**, and **Measure scroll** buttons. **Menu** and **See all** say, in plain words, that those screens are not in this test. **Take photo (phone only)** says the camera is the phone’s job. **Open this sample** scrolls to the photos and the map.
- The map says **“Map works offline — loaded from this computer.”**

Proof from this Linux machine (Wine 9, no WebView2 runtime, so the page itself stays blank):

- `file` reports `PE32+ executable (GUI)`, not a console program.
- The embedded manifest contains `PerMonitorV2`.
- Wine’s window list showed one app window, `Reclamation`, at **1280×800+160+50** on a 1600×900 desktop. No `cmd` window.
- `data/shell.log` recorded `dpi=96 outer=1280x800 at 160,50 client=1272x766`.

The screenshot is `evidence/windows-frame-wine.png`. The black middle is the empty frame. Wine cannot draw WebView2, so the buttons and the map still have to be confirmed on the Windows PC.

Replace the whole `dist/reclamation-windows` folder. The exe copies `ui/` into `data/` on each launch, so the new map line and buttons show up even if an older `data` folder is still there.

## Where the builds are

Copy these. They are sideload builds, signed only so Android will install them. The signing key was generated locally (`spike-sideload`). It is not a Play Store certificate and it was not bought.

| Device | Path |
| --- | --- |
| Windows | `dist/reclamation-windows/` — run `reclamation.exe` from that folder. `ui/` and `map.mbtiles` have to stay beside it. |
| Android | `dist/reclamation-spike.apk` — contains both `arm64-v8a` and `x86_64`. A phone uses the arm64 library. |

Windows 11 already has the WebView2 runtime. If the window stays blank on an older Windows 10 PC, install Microsoft's free Evergreen WebView2 runtime. This folder does not include that installer.

## What the owner should test by hand

This machine is Linux. It ran the Android emulator. It cannot launch a Windows GUI, and it cannot boot an arm64 Android image.

On the Windows PC (use the round 2 build, not the first exe):

1. Replace the `dist/reclamation-windows` folder and double-click `reclamation.exe`. The window should open large and centered, with no console behind it.
2. Click **Home**, **Photos**, **Map**, and **Measure scroll**. **Menu** and **See all** should say they are not in this test. **Take photo (phone only)** should say the camera is for the phone.
3. Turn off the network. The map should still show, with the line “Map works offline — loaded from this computer.”
4. Click **Add**, close the app, open it again. The project should still be there. If something fails, `data/shell.log` next to the exe has the startup note.

On the phone (this is the arm64 run this spike could not do):

1. Copy `reclamation-spike.apk` to the phone and install it. Allow install from this source. No store account.
2. Open the app. If it opens and the sun-test screen appears, the arm64 library loaded.
3. Turn on airplane mode. Scroll to the map. The pin should still be on the topo.
4. Tap **Take photo**, take one, then swipe the app away. Open it again. The photo should still be in the timeline.
5. Tap **Load 500 thumbnails**, then **Measure scroll**. The readout's `p95_ms` should stay under about 32 on a mid-range phone. The emulator, with software graphics, already measured 16.67 ms. A real phone is the number that matters if the emulator ever felt unfair.
6. Outdoors, the type on the sun-test cards should stay easy to read. The emulator measured 8.26:1 or better.

## Commands and what they printed

Host toolchain: rustc 1.100.0. Android SDK 34, NDK 27.2.12479018, emulator 37.3.10, system image `google_apis` API 34.

```bash
cargo test -p reclamation-core
bash tools/build-windows.sh
bash tools/build-android.sh
```

Host tests: 18 library tests, the UI token test, and 3 sync tests, all passed.

Rebuild timing from the host test:

```text
REBUILD_1000_MS 25
```

Sync property test:

```text
SYNC_TRIALS 24 PUTS 117
```

Android emulator (x86_64, Pixel 6, 1080×2400, software graphics, virtual scene camera). Install, then:

```bash
adb install -r -t dist/reclamation-spike.apk
adb shell am start -n app.reclamation.spike/.MainActivity --es phase core
adb shell am force-stop app.reclamation.spike
adb shell am start -n app.reclamation.spike/.MainActivity --es phase core-verify
```

Same pattern with `phase` set to `contrast`, `map`, `scroll`, `camera`, and `camera-verify`.

Shell calling the core (first open):

```text
SPIKE_NATIVE_OPEN {"id":1,"ok":true,"result":{"device_id":"android-phone","events":0,"max_skew_ms":600000,"rebuild_ms":21,"version":"spike-r1"}}
SPIKE_LOCAL /app.css
SPIKE_LOCAL /app.js
SPIKE_REPORT {"phase":"core","ok":true,...,"events":4}
```

After force-stop:

```text
SPIKE_NATIVE_OPEN {..."events":4,"rebuild_ms":228...}
SPIKE_REPORT {"phase":"core-verify","ok":true,"events":4}
```

Contrast and taps, measured in the system WebView:

```text
min_contrast 8.26
min_tap_px 48
Overdue 8.73, titles 16.39, secondary lines 8.26, Due soon 8.46
every button at least 48×48
```

Map:

```text
{"loaded":4,"missing":0,"zoom":12,"lat":39.32,"lon":-110.02,"leaflet":false}
```

Scroll of 500 thumbnails:

```text
seeded in 5483 ms
frames 54, p50_ms 16.67, p95_ms 16.67, max_ms 550, over_32ms 2
```

The 550 ms sample is a single hitch, not the typical frame. p95 stayed on a 60 fps cadence.

Camera, then force-stop:

```text
top activity com.android.camera2/com.android.camera.CaptureActivity
SPIKE_CAMERA_SAVED {"ok":true,"bytes":75705,"sha256":"479fb3ac3b4fb83571bbcf649625a31cd9a0b35896651f3ad57a6b819a08d54f"}
SPIKE_REPORT {"phase":"camera-verify","ok":true,"photos":501}
```

The file on disk after restart was 75,705 bytes, named by that hash. `changes.log` was 563,584 bytes. Rebuilding those 2,014 events took 32 ms.

Screenshots from the emulator are in `evidence/`.

## Engineering choices

- One edit is one JSON line. The log is append-only. A crash can leave a half line at the end; open drops that tail and keeps every finished line.
- SQLite is deleted and rebuilt from the log every time the core opens. It is not synced. Rebuilding a couple of thousand events is tens of milliseconds, so the index does not need its own migration story.
- Ordering is a hybrid clock: milliseconds, a counter, then the device id, written as fixed-width text so every device sorts it the same way. The counter keeps one device ordered when its clock stalls or jumps backward. A peer stamp more than 10 minutes ahead of the local clock is stored and can still win last-writer-wins, but it does not drag this device's later stamps into the future. Equal stamps break ties by device id. Losers stay in the log and in the history query.
- Sync uploads a new batch file and new JPEGs under `devices/{this-device}/` only. The test server rejects DELETE and MOVE, and rejects a PUT that would change an existing file. Retries of the same bytes are allowed. Downloaded photos are kept only when the bytes hash to the file name.
- The map reader speaks MBTiles (TMS row flip). The screen asks for XYZ tiles and draws them on a canvas. No tile URL leaves the device.
- The brief's starting accent `#155E9C` (6.75:1), "due soon" `#8A5A00` (5.93:1), and "overdue" `#A3341F` (6.84:1) are under 7:1 on white. The test screen uses `#0F4C81`, `#6B3E00`, and `#7A2E22` so every text pair on the screen clears 7:1. Status is a word plus an icon, not color alone.

## Phone hand-test round 2

The owner installed `dist/reclamation-spike.apk` on a Pixel (arm64). The offline map pin worked. Take photo did not: after the system camera returned, nothing was saved, the app froze, and a force-stop still froze the next launch. Load 500 thumbnails and Measure scroll were never reached.

The freeze came from handling the picture on the UI thread. The capture path lived only in memory, so a recreated activity lost it, and the save read the whole camera file, base64-encoded it, and decoded it before the screen could draw. A 12 megapixel photo is enough to freeze that thread. The next launch could sit on the same work.

What changed in version **spike-r2** (`versionCode` 2):

- The capture path and project id are written to `pending-capture.json` before the camera opens. A recreated activity, including after the process dies, reads that file. The camera app is also granted write permission on the FileProvider URI.
- Hashing, shrinking, and the thumbnail run on a background thread. The screen says **“Saving photo…”**. The UI thread does not wait. A save that runs longer than 20 seconds is skipped with a plain sentence, and it is not tried forever (two attempts, then skip).
- A stored photo’s long edge is at most **2560** pixels. The thumbnail is at most 320. The new photo is shown in Photos as soon as the save finishes.
- **Share log** writes a plain-text note (version, phone model, Android version, the last 200 log lines, and the last crash if one was saved) and opens the Android share sheet. The app cannot read the system ANR file; the note says so.
- If a launch dies before the screen is up twice in a row, the next open is safe mode: leftover photo work is skipped and the screen still comes up.

Host check: a 3000×1200 JPEG was stored with its long edge at most 2560, and a thumbnail was written. `cargo test -p reclamation-core --lib photos::tests` passed.

The replacement package is `dist/reclamation-spike.apk`. `aapt dump badging` reports `versionCode='2' versionName='spike-r2'` and native code `arm64-v8a` and `x86_64`. It installs over the old one.

Emulator check, and where it stopped: with **Don’t keep activities** on, version spike-r2 opened the system camera (`com.android.camera2`) and logged `SPIKE_PAGE` then `SPIKE_CAMERA_INTENT` without blocking startup (`SPIKE_CORE_READY` in 121 ms). A later retry of the full script (shutter, a 4000×3000 photo, force-stop during save, relaunch) did not run. The emulator process sat idle after “Activated packet streamer for bluetooth emulation” and never reached adb. That script still needs a phone or a working emulator.

On the Pixel, install this build (it should say spike-r2), take a photo, and confirm Photos shows it without a freeze. If it misbehaves, tap **Share log** and send the note.

## Left undone

- The product UI, phases, and real project flow. This screen is a sun test, a timeline, and a map.
- The Windows window was not opened here. The exe is a real PE32+ build; only a Windows PC can show it.
- The arm64 library was not loaded here. The emulator's own message: `Avd's CPU Architecture 'arm64' is not supported by the QEMU2 emulator on x86_64 host.`
- Sync was proved against a local WebDAV test server, not the Synology. The client only speaks MKCOL, PUT, GET, HEAD, and PROPFIND. A first real NAS sync is still a hand test for later, not for this spike.
- No accounts, no store listing, no paid certificate, no network calls except the local test server (and, while building the fixture, the public USGS tile service). The app does not contact USGS.
