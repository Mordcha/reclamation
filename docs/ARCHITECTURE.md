# Approved architecture (owner yes Nov 21, 2026) — section 10 of the redesign brief

## 10. Our own architecture, designed from the needs up (added Sat Nov 21, 2026, Mountain Time)

You rejected Avalonia/Uno and said: <i>"It feels like you are so concerned with a prepackaged app that we're not considering what it would take to create our own. An existing system is good, but only if it serves our needs directly."</i> So this section stops ranking frameworks. It starts from what Reclamation must do, designs each layer, and only borrows a piece where it serves a need directly. Design only: nothing was built, no code written, nothing bought or signed up for, and no other bot was messaged.

<callout icon="🏗️" color="green_bg">
**The recommendation in plain words**

- **One small "core" program we write ourselves,** in Rust (a fast, safe language that runs unchanged on Windows and Android). It holds all the logic: projects, phases, to-dos, photos, map points, the sync engine and the map-tile cutter.
- **The truth is a simple, readable change log.** Every edit becomes one line of text in a file. A SQLite database (a single-file database) is rebuilt from that log as a fast index. Photos are plain JPEG files named by their fingerprint.
- **Sync is ours too:** each device only ever adds its <i>own</i> files to one folder on your NAS. Two devices never write the same file, so the NAS needs nothing but plain file storage (Synology's WebDAV add-on), reached through Tailscale.
- **One set of screens,** written in plain HTML/CSS (the language of web pages), drawn by the web view built into Windows and Android. A web view is the page-drawing engine every Windows and Android device already has. We use only that drawing engine and write the two tiny "shells" around it ourselves. **Honest note:** this drawing part is the same one inside the rejected Tauri and Capacitor. Here it is only a part: no framework, no add-ons, no Tauri tooling. It's chosen because it's the thinnest proven way to draw a custom, polished design on both devices from one set of screens.
- **Escape hatch:** the core talks to the screens through simple messages. If the phone ever doesn't feel right, we can rewrite **just the Android screens** natively later without touching the core or sync.
</callout>

```mermaid
flowchart LR
  subgraph Laptop["Windows laptop"]
    WS["Windows shell (ours, ~400 lines)<br/>window + WebView2"] --> UI1["Screens (ours)<br/>HTML/CSS/TypeScript"]
    WS --> C1["Core (ours, Rust)<br/>data · sync · photos · tiles"]
  end
  subgraph Phone["Android phone"]
    AS["Android shell (ours, ~600 lines)<br/>Kotlin + System WebView + camera app"] --> UI2["Same screens (ours)"]
    AS --> C2["Same core (ours, Rust)"]
  end
  C1 <-- "change files + photos<br/>(WebDAV over Tailscale)" --> NAS[("Your NAS<br/>plain folder: Reclamation-sync")]
  C2 <-- "change files + photos" --> NAS
  NAS --- REL["releases folder<br/>(app updates)"]
  USGS["USGS topo map tiles<br/>(public domain)"] -. "cut once per project, when online" .-> C1
```

### 10.1 What the app must do (the needs that drive every choice)

1. One person, one laptop (Windows) and one phone (Android). Laptop first.
2. 3–8 real projects, each moving through 9 phases, with to-dos, dates, photos and a location.
3. Everything works with no signal, for days.
4. Lots of photos: take them in the field, see them as a timeline, compare before/after.
5. A simple map of each project that works offline.
6. A polished, calm, sun-readable look that Face designs once.
7. Laptop and phone stay matched through your NAS. No cloud company, no accounts.
8. Low upkeep: code written and maintained by a Cursor cloud agent (which works on Linux); you never touch code.
9. Your data stays readable and movable even if the app disappears.

### 10.2 Layer by layer: build our own vs use a part

#### A. Data model and on-device store

**What we store** (our own design):

| Thing | Main fields |
| --- | --- |
| Project | name, cover photo, current phase, location point, project type (open list, since types are still to be decided), created date |
| Phase change | project, from → to, date, note |
| To-do (action item) | project, title, due date, done date, "needs attention" flag |
| Photo | fingerprint, project, date taken, GPS position (if the phone recorded it), photo point, caption, phase when taken |
| Photo point | project, name ("NE corner looking south"), position, compass direction (for before/after) |
| Map point | project, label, position, kind (gate, stockpile, plot…) |
| Details | flexible labeled fields (approvals, bond, contacts) defined by a small field list, so new project types need no database redesign |

**Options compared:**

| Option | Good | Bad | Verdict |
| --- | --- | --- | --- |
| Plain files only (one JSON file per project) | Readable, easy to copy | Slow to search across projects; two devices editing one file = conflicts | Not alone |
| SQLite only (like v1's `vault.sqlite`) | Fast, proven, one file ([SQLite as an app file format](https://www.sqlite.org/appfileformat.html)) | A binary file you can't merge between two devices; copying it while open can corrupt it | Not alone |
| **Our own change log + SQLite as a rebuildable index** | The log is plain text, readable in Notepad, and is what syncs. SQLite is just a fast index rebuilt from it | We write the log and rebuild logic (\~1,500 lines) | **Recommended** |

**The vault folder** (portable: copy it anywhere and the app opens it):

```javascript
Reclamation.vault/
  vault.json                 format version, list of devices
  log/<device>/<year-month>.jsonl   the truth: one change per line, only that device writes here
  snapshots/<date>.json.gz   occasional "everything as of today" summary, for fast start-up
  media/originals/ab/abcd…jpg   full photos, named by fingerprint, never overwritten
  media/display/…            screen-size copies (synced)
  media/thumbs/…             tiny copies (made on each device, not synced)
  tiles/<project>.mbtiles    that project's offline map
  cache/vault.sqlite         fast index, rebuilt from the log, never synced
```

JSON Lines is a plain-text format with one record per line ([jsonlines.org](https://jsonlines.org/)). A typical change line reads like: `{"at":"2026-11-21T14:02:11-07:00","dev":"phone","rec":"todo/8f2…","field":"done","value":"2026-11-21"}`.

**Inspectable:** an "Export everything" button writes CSV files (spreadsheet tables) plus the photos to a normal folder. **Borrowed part:** SQLite through `rusqlite` ([rusqlite](https://github.com/rusqlite/rusqlite)). It directly serves fast search and sorting. **Owned:** the schema, the log format and the rebuild.

#### B. Sync engine (one user, two devices, your NAS, approved)

**Our own design. No sync library.**

- **Each device writes only its own files.** The phone appends to `log/phone/…`, the laptop to `log/laptop/…`. Photos go to `media/` under their fingerprint (SHA-256, a standard way to give every file a unique ID from its contents), so the same photo always has the same name and is never overwritten. Result: **two devices never write the same file**, so the NAS can't have a write conflict.
- **Sync = "send what I have that the NAS doesn't, fetch what it has that I don't."** Uploads go to a temporary name first and are renamed when complete, so a dropped signal never leaves a half file.
- **Conflict rule:** if both devices changed the <i>same field</i> of the <i>same record</i> while offline, the **later edit wins**. "Later" uses a hybrid logical clock, a timestamp that stays correct even if one device's clock is a bit off ([HLC paper](https://cse.buffalo.edu/tech-reports/2014-04.pdf)). Ties go to the laptop. The losing value stays in the history, and the app shows a small "changed on both devices, kept the 2:14 PM edit" note. Deletes are recorded as "deleted" marks, so they sync too. Photos can't conflict.
- **When it syncs:** on opening the app, about 10 seconds after an edit, and every 5 minutes while the NAS is reachable. A status line reads "Synced 2 min ago" or "Offline: 3 changes waiting".
- **What runs on the NAS: nothing we wrote.** Only Synology's WebDAV Server add-on, which shares a folder over secure web ([Synology WebDAV](https://kb.synology.com/en-us/DSM/help/WebDAVServer/webdav_server); WebDAV is an open standard, [RFC 4918](https://www.rfc-editor.org/rfc/rfc4918)), plus Tailscale, which is already installed ([Tailscale on Synology](https://tailscale.com/docs/integrations/synology)). A tiny NAS service of our own isn't needed. The file design removes the need.

| Option | Verdict |
| --- | --- |
| **Our own change log + photo-by-fingerprint (above)** | **Recommended.** About 1,500 lines plus a test that simulates two devices making random offline edits and checks they always end up identical. Fits exactly one user and two devices |
| Existing sync engines (PowerSync, ElectricSQL, Automerge, CR-SQLite; see section 2.3) | Built for many users or need servers and databases on the NAS. More machinery than the need. Not chosen |
| Copying the SQLite file with a file-sync tool | Corrupts or duplicates the database. Not chosen |

The idea follows the "local-first" principles from Ink & Switch, the research lab that coined the term: your data lives on your devices and the server is just a meeting point ([Local-first software](https://www.inkandswitch.com/essay/local-first/)).

#### C. Photo pipeline

- **Capture (phone):** the app asks Android's own camera app to take the picture ([Android camera intents](https://developer.android.com/media/camera/camera-intents)). This borrows the best camera on the phone with no camera code of ours. **Laptop:** add photos from a folder or drag them in.
- **On save (ours):** fingerprint the file, read the date and GPS from the photo's built-in data (EXIF) with a small reader ([exif-rs](https://github.com/kamadak/exif-rs)), then make a **display copy** (about 2,000 px wide, \~0.5 MB) and a **thumbnail** (\~400 px, \~30 KB) with a standard image library ([image](https://github.com/image-rs/image)).
- **Timeline (ours):** photos by date, grouped by phase. Only thumbnails that are on screen get loaded, so 3,000 photos scroll like 30.
- **Before/after (ours):** each photo can be tagged to a **photo point** (a named spot and direction). The app pairs the earliest and latest photo at each point and shows a slider. Later, optionally, a "line it up" ghost overlay of the old photo while taking the new one.
- **Storage math** (8 projects × 400 photos = 3,200 photos):
  - **Originals:** \~4 MB each, about 13 GB, on the laptop and the NAS.
  - **Phone:** keeps display copies of everything (about 1.6 GB) and originals only until they're safely on the NAS.
  - **Thumbnails:** about 100 MB on each device.

#### D. Offline map

- **Map pictures (borrowed, free):** USGS Topo tiles are public domain and good for Intermountain West land ([USGS Topo service](https://basemap.nationalmap.gov/arcgis/rest/services/USGSTopo/MapServer/)).
- **Tile cutter (ours):** when online, the core downloads the tiles for a project's area at zoom levels 10–16 into one file per project, in the open MBTiles format ([MBTiles spec](https://github.com/mapbox/mbtiles-spec)). A \~5 × 5 km site is roughly 160 tiles, about 5–10 MB. It syncs to the phone like any other file.
- **Map viewer (ours):** about 700 lines of drawing code. Tiles, pan, pinch-zoom, pins for map points and photo points, a "you are here" dot, and the USGS credit line. No map library: the need is small, and owning it means it matches Face's sun-readable style.
- **Fallback part if the viewer's touch feel isn't good enough in the test:** Leaflet, a small, long-stable open-source map viewer (\~40 KB). It slots into the same place.

#### E. Screens (the UI layer) and the shell question

| Option | What it means | Good | Bad | Verdict |
| --- | --- | --- | --- | --- |
| 1. Draw everything ourselves (own renderer on the graphics card) | Write our own text layout, scrolling, typing, accessibility | Total control | Months of work just to reach basic text boxes; a huge, risky codebase | No |
| 2. Native screens per platform over one shared core (WinUI 3 on Windows + Jetpack Compose on Android) | Two sets of screens, one core | Most native feel on each | Two UIs to design, build and fix forever (\~1.8× the screen work). WinUI must be built and tested on a Windows machine, which the cloud agent doesn't have. Face's design is translated twice | Second choice, kept as the escape hatch for Android only |
| **3. One set of screens in HTML/CSS, drawn by each system's built-in web view, inside two tiny shells we write** | Windows: our \~400-line Rust program opens a window with **WebView2**, which is part of Windows 11 and installed on almost all Windows 10 PCs ([Microsoft WebView2 distribution](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/distribution)). Android: our \~600-line Kotlin program with **Android System WebView** ([Android WebView](https://developer.android.com/develop/ui/views/layout/webapps/webview)) | One set of screens. Face's mockups map straight to it. The cloud agent can render and screenshot every screen on Linux. Text, scrolling, images and typing come from engines Microsoft and Google update for free | Not quite as smooth as a fully native Android app; we must keep pages light | **Recommended** |

**How the pieces talk (ours):** the screens send small messages such as `{"do":"todo.done","id":"8f2…"}` to the core and get answers back. The core is compiled once for Windows and once for Android, using standard Rust build helpers that work from Linux ([cargo-xwin](https://github.com/rust-cross/cargo-xwin) for Windows, [cargo-ndk](https://github.com/bbqsrc/cargo-ndk) for Android). On Windows the shell uses Microsoft's WebView2 bindings for Rust ([webview2-rs](https://github.com/wravery/webview2-rs)).

**Why this isn't Tauri again:** Tauri is a whole package: its own window manager, add-on system, configuration, mobile build tooling and updater. We're taking only the one piece that directly serves a need, the system web view, and writing everything else ourselves. **Why it's the right part:** it's the only thin way to get one custom design onto both devices without building a text engine, and it's maintained by Microsoft and Google rather than by us.

#### F. Packaging and updates (sideload, no app stores)

- **Windows:** one small program installed in your user folder, with a Start-menu shortcut made on first run. It isn't code-signed, so Windows SmartScreen shows "Windows protected your PC" the first time, and you click **More info → Run anyway** ([SmartScreen](https://learn.microsoft.com/en-us/windows/security/operating-system-security/virus-and-threat-protection/microsoft-defender-smartscreen/)). A code-signing certificate would remove that but costs money yearly, so it is not proposed.
- **Android:** an APK (Android app file) signed with our own key ([app signing](https://developer.android.com/studio/publish/app-signing)). All future updates must use the same key, so the key is stored safely in two places.
- **How updates reach both (ours):**
  - **Publishing:** each new version goes into a `releases` folder on the NAS with a small "latest version" note and a check-sum. Each release is signed with our own release key so the app can tell it's genuine.
  - **Windows:** when the NAS is reachable, the app sees the new version, downloads it, checks the signature and swaps it in on the next restart.
  - **Android:** the app downloads the new APK and hands it to Android's installer. Android shows one "Update" button to tap; it can skip even that for an app updating itself on recent Android versions ([PackageInstaller rules](https://developer.android.com/reference/android/content/pm/PackageInstaller.SessionParams)).
- **Who puts releases on the NAS:** the cloud agent builds them, and Claim copies them into `/volume1/Grok Bot/Reclamation/releases/`, the one NAS folder bots may write to. Your project data lives in your own share, which bots never touch.

### 10.3 Own vs borrow

| We build and own | We borrow (each serves one need directly) |
| --- | --- |
| Data model and field list | SQLite via rusqlite: fast local index |
| Change-log format, snapshots, rebuild | OS web views (WebView2, Android System WebView): drawing the screens |
| Sync engine and conflict rule | Android's own camera app: taking photos |
| Photo pipeline: fingerprinting, copies, timeline, photo points, before/after | image and exif-rs libraries: resizing photos, reading date/GPS |
| Map tile cutter and map viewer | USGS Topo tiles and the MBTiles format: map pictures and the file layout |
| All screens and the design system (from Face's lock) | Standard fingerprint and signature code (SHA-256, Ed25519) |
| The message bridge between screens and core | A plain web (HTTP) client: talking WebDAV |
| Windows shell (\~400 lines) and Android shell (\~600 lines) | Synology WebDAV Server + Tailscale: the NAS meeting point |
| Updater and release signing | Rust, Android SDK, cargo-ndk, cargo-xwin: build tools only |

### 10.4 Effort and upkeep (honest)

**Size:**

- **Core:** about 5,000–7,000 lines of Rust, including about 2,000 lines of tests.
- **Screens:** about 6,000–8,000 lines of HTML/CSS/TypeScript.
- **Shells:** about 1,000 lines.
- **Total:** roughly 13,000–17,000 lines, similar in size to v1.

**What carries over from v1:** some of v1's Rust database code, its tests and parts of its TypeScript can be lifted where they fit. The Tauri package itself is removed.

**Time,** in cloud-agent working time with your reviews between phases. These are estimates, not promises:

| Phase | What | Time |
| --- | --- | --- |
| 0. Spike (riskiest unknowns first) | See 10.5 | 3–4 days |
| 1. Core + sync | Data model, change log, rebuild, sync, two-device simulation tests, bare debug screen | \~2 weeks |
| 2. Screens on Windows | After Face's lock: home tiles, sidebar, project page, quick-create, coming-up, settings | \~3 weeks |
| 3. Photos + map | Capture, copies, timeline, before/after, tile cutter, map viewer | \~2 weeks |
| 4. Android | Shell, phone layouts, camera, background sync | \~2 weeks |
| 5. Packaging + updates | Windows install, signed APK, NAS releases, updater | \~1 week |
| **Total** |  | **about 10–11 weeks** |

**Upkeep after launch:**

- **Agent work:** a few small cloud-agent sessions a year, mainly the yearly Android version bump, library updates and bug fixes. The web views update themselves through Windows and Google.
- **Your side:** tap "Update" on the phone, and keep the NAS WebDAV add-on running.
- **Cost:** no purchases. It uses the existing Cursor plan.

### 10.5 The spike: test the riskiest unknowns first (3–4 days, throwaway code)

1. The Rust core runs on Android (called from Kotlin) and on Windows, built entirely on Linux.
2. A web-view timeline of **500 thumbnails** scrolls smoothly on a mid-range Android phone and on the laptop.
3. Phone camera app → photo fingerprinted and stored → visible after restart.
4. Two simulated devices edit offline, then sync through a WebDAV folder over Tailscale and end up identical under the conflict rule. A local test folder stands in until the NAS share exists.
5. USGS tiles cut for one area. Our map viewer pans and pinch-zooms offline. If it feels clumsy, try Leaflet in the same spot.
6. Text and buttons meet the section 3.7 sun targets on the phone outdoors.

**Decision rules:**

- **Item 2 fails on Android:** keep everything else and plan native Android screens (option 2, Android only). This adds about 3–4 weeks.
- **Item 5 fails:** use Leaflet.
- **Item 1 fails:** stop and report. That would challenge the whole design.

### 10.6 What we give up

- **No ready-made add-ons.** Every device feature (camera hand-off, files, updates, sync) is code we own and must fix ourselves.
- **More of our own code** (\~15,000 lines) for the cloud agent to keep healthy, versus leaning on a framework's.
- **Slower start.** The first usable app arrives later than with a packaged framework, because sync, map and updater are written from scratch.
- **Android feel.** A web-view screen is a notch less smooth than a fully native Android app. The escape hatch covers this at extra cost.
- **Windows "unknown publisher" warning** on first install, unless a paid code-signing certificate is bought later.
- **No app-store safety net.** Updates come only from your NAS, so the Android signing key must never be lost.
- **No automatic off-site backup.** Still parked. The NAS copy is in the same building as the laptop.

### 10.7 Needs an owner yes (relay through Chief)

1. **Accept this custom architecture:** our own core, sync, photo pipeline, map and updater; one set of web-view screens in two tiny shells; native Android screens kept as the escape hatch.
2. **Run the 3–4 day spike first** (throwaway code; the Android part is installed on your phone by copying the app file).
3. **Create the NAS sync share** (suggested `/volume1/Reclamation-sync`, owned by your account) and turn on the WebDAV Server add-on. You do this by hand; numbered steps come after your yes.
4. **Releases folder** at `/volume1/Grok Bot/Reclamation/releases/`, where Claim drops new versions for both devices to pick up.
5. **Where the Android signing key and release-signing key are kept** (two safe places you choose). Losing the Android key means a one-time reinstall on the phone.
6. **Accept the Windows "Run anyway" warning** instead of buying a code-signing certificate.
7. **USGS topo maps** for offline maps (public domain, no account).
8. **Face** designs the screens for this setup (section 5 still applies; web CSS is back as the styling language).

Every link above returned HTTP 200 on Nov 21, 2026.
