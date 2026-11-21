# Reclamation test app — design drift audit

**Date:** Saturday, Nov 21, 2026, afternoon (America/Denver)  
**Scope:** read-only. No code was changed, and nothing was pushed or sent.

The owner said the test app drifted from the formatting and design, and that each change moved further from the sketch he approved. That is correct. The test screens were never built from Face's locked look. They started as a one-page "sun-test" harness, and the later Windows fix added more test chrome on top.

## Verdict

The test app and Face's locked sketch are not the same product on screen. Shared pieces are few: a white page, a pale card fill, dark text, a "Needs you" heading, status as a word plus an icon, and 48 px tap targets. Almost everything else is off — colors, type, sidebar, tile size, empty state, map placement, and wording. The real build should throw this spike UI away and start from Face's `index.html` and CSS.

## Sources

| What | Where |
| --- | --- |
| Locked look (source of truth) | `/workspace/design/reclamation/v1/` — `LOOK.md`, `index.html`, `style.css`, `shared/`, 26 official shots in `shots/` (laptop 1440×900, phone 390×844) |
| Owner's first-round pick | `/workspace/design/draft/reclamation-r1/` — Layout "Roomy tiles", Palette "Paper" |
| Baseline screens | `/workspace/claim/redesign-brief-2026-11-20.md` section 3 |
| Test app, round 2 (the Windows build the owner last tried) | `/workspace/claim/spike-r2/src/ui/` on branch `spike/custom-core-r1` |
| Commit history (clone) | `/workspace/claim/spike-audit` — `origin/spike/custom-core-r1`, latest commit `b10b030` |
| This audit's renders | `/workspace/claim/drift-audit/shots/` at **1280×800** (laptop) and **412×915** (phone) |
| Side-by-side plates | `/workspace/claim/drift-audit/side-by-side-*.png` |
| Measured tokens | `/workspace/claim/drift-audit/metrics.json` |

Face locked the look at **8:15 AM MT** on Nov 21, 2026. The first spike UI commit was 28 minutes later and did not use those files.

## How each change drifted further

The spike UI was added as a sun-test and core-harness screen. It was never a copy of the sketch. Later "fixes" made it look even less like Home.

| When (America/Denver) | Commit | What happened on screen |
| --- | --- | --- |
| Nov 21, 8:15 AM MT | Face look v1 locked | Roomy tiles + Paper. Sidebar, 2-across photo tiles, dashed empty tile, Inter, locked color tokens. |
| Nov 21, 8:43 AM MT | `6c25e7a` — "Add the sun-test screen…" | **First UI.** New stylesheet, not Face's. Invented darker accents from the brief's *starting* colors, not from `LOOK.md`. No sidebar. Hamburger + "Home" + "+" top bar. Empty "Add your first project" card sits above dummy Needs you and a dummy project tile. Test buttons: Take photo, Load 500 thumbnails, Measure scroll, Show map pin, Check contrast. Map and photo timeline are extra sections on the same page. Font is Segoe UI / Roboto / Arial. |
| Nov 21, 8:53 AM MT | `6e15771` — "Add the WebView shells…" | Same UI, packed in a tiny default window with a command window behind it. This is the first Windows build the owner saw: hamburger, beige first-project card, title cut off (he reported it as "Hor[ne]"). |
| Nov 21, 4:08 PM MT | `ffba19c` — "Open the Windows shell at a normal size…" | Window size and the command window were fixed. **The screens moved further from the sketch:** hamburger and "+" became the words **Menu** and **Add**; a new button row **Home / Photos / Map / Measure scroll** was added; the sample tile got **Open this sample**; "Take photo" became **Take photo (phone only)**; the map caption was rewritten. |
| Nov 21, 4:10 PM MT | `ee7cdca`, `879831e` | Round-2 Windows and phone builds shipped with that round-2 UI. No further layout change. |
| Nov 21, 4:17 PM MT | `b10b030` — camera/hang fix | One more test button, **Share log**, landed on the branch HEAD. It is not in the round-2 extract that was screenshotted for this audit (`/workspace/claim/spike-r2/src/ui`), but it is in `/workspace/claim/spike-audit/ui/index.html`. |

Round 1 was already a harness, not the sketch. Round 2 kept every one of those gaps and added a test navigation bar. That is the "each change" the owner saw.

## Drift table

Measurements below are from the rendered laptop view (1280×800) unless noted. "Fix" is for the real build, not a patch to this spike UI.

| Area | Face's approved sketch | Test app now | Commit that introduced it | Fix |
| --- | --- | --- | --- | --- |
| Starting files | `v1/index.html` + `shared/base.css` + `shared/layout.css` + `style.css` | A new `ui/app.css` / `ui/index.html` written as a "sun-test screen." Face's files are never imported. | `6c25e7a` | Use Face's HTML/CSS as the visual starting point. Do not keep the spike stylesheet. |
| Accent blue | `#124E83` (`LOOK.md` `--accent`) | `#0F4C81` — a darker blue invented so the brief's starting `#155E9C` would clear 7:1. Face had already locked a passing blue. | `6c25e7a` (`contrast.rs` + `app.css`) | Use the locked token `#124E83`. Do not invent a third palette. |
| Due soon | `#6B4600` | `#6B3E00` | `6c25e7a` | Use `#6B4600`. |
| Overdue | `#8E2A17` | `#7A2E22` | `6c25e7a` | Use `#8E2A17`. |
| Secondary text | `#45443F` | `#4B4A47` (the brief's starting Paper secondary, not the lock) | `6c25e7a` | Use `#45443F`. |
| Line / hair | `--line` `#8A8883` for buttons and meaning; `--hair` `#D9D8D4` for decoration only | One token `--line` `#D9D6CF` (almost hair, used as button borders). No `--hair`. Cards have **no** 2 px border. | `6c25e7a` | Restore both tokens and the 2 px card hairline. |
| Missing tokens | `--side #F3F2EF`, `--strip #EDECE8`, `--accentsoft #E6EEF6`, `--done #1D5C33`, `--info #124E83` | None of these exist. No selected-row wash, no photo label strip, no Synced / On track / This week greens and blues. | `6c25e7a` | Copy the full Paper token set from `LOOK.md` / `shared/base.css`. |
| Font | Inter, fallback "Segoe UI", system-ui. Weights 500 / 600 / 700 / 800. | `"Segoe UI", Roboto, "Helvetica Neue", Arial, sans-serif`. No Inter. | `6c25e7a` | Load Inter. Keep the fallbacks Face listed. |
| Type sizes (laptop) | Body 16 px, line-height 1.45; page title 30 px / 700; tile title 22 px; key date 20–32 px; nothing under 15 px | Body always 17 px, line-height 1.35; page title **22 px**; project name **20 px**. No big date. | `6c25e7a` | Follow the type table in `LOOK.md` section 2. Phone may stay at 17 px body; laptop body is 16 px. |
| Spacing and shape | Page padding 32 px laptop / 16 px phone; tile gap 28 px; card padding 20 px; tile radius **14 px**; button radius 10–12 px; content max width 1200 px | Page padding 16 px even on laptop; card padding 16 px; card radius **16 px**; button radius 12 px; no max width. The single project "tile" is **1248×423** at 1280 wide (full bleed), not two 458×475 tiles. | `6c25e7a` | Use Face's spacing variables in `style.css` (`--gap`, `--radius`, `--maxw`, `--cols: 2`). |
| Sidebar | 272 px Notion-like left sidebar: brand, Fold, Search, Home / Coming up / Photos / Settings, project list with 32 px thumbs, "+ New project", sync line at the bottom. Folds to a 76 px icon rail. On the phone, a 300 px slide-out from ☰ with a Close button and a dimmed backdrop. | **No sidebar.** A top "Menu" button that only says "No menu in this test yet." Round 1 at least used a ☰ and a + , which is closer to the phone top bar. Round 2 turned those into the words **Menu** and **Add**. | Missing from `6c25e7a`; words **Menu** / **Add** in `ffba19c` | Build the sidebar from Face's markup and `layout.css`. Phone: ☰ + "+" , not the words Menu and Add. |
| Top-level navigation | Sidebar only. No second nav row. | A wrap row of buttons: **Home, Photos, Map, Measure scroll**. On the phone, "Measure scroll" wraps to a second row. | `ffba19c` | Remove this row. It is test chrome. |
| Home layout | "Needs you" strip (up to 5 cards in one row, 78% swipe cards on the phone) + two big 2:1 photo tiles + a dashed "+ New project" tile. One main button: **+ New project**. | One full-width Needs you card, then one full-width sample tile with a flat 140 px color-band "photo." No second tile, no dashed "+ New project" tile, no 2-column grid. | `6c25e7a` | Follow `LOOK.md` section 4 and brief 3.3. |
| Photo on a tile | Illustrated 2:1 landscape (measured 454×227) with a solid `--strip` label under it (name 22 px + site). No text on the photo. | A 140 px-tall 3-band gradient (sky / sand / green), no strip, name and site sit on the card body in smaller type. | `6c25e7a` | 2:1 photo + solid strip. Keep Face's placeholder scenes until real photos exist. |
| Progress bar | 10 px, 2 px `--line` border, accent fill, rounded 6 px. | 10 px pill (radius 99), track `#D5D2CB`, no border. | `6c25e7a` | Use Face's `.bar` rule. |
| Next-item typography | "Approval needed by" then a **20 px / 700** "Due date" with the status word + icon on the right. | "Approval needed by" in secondary, then a "Due soon" status line. No big date. | `6c25e7a` | Restore the date hierarchy. Real data uses friendly dates ("Due Mon, Dec 14 · in 3 weeks"). |
| First run / empty | One large dashed "+ Add your first project" tile. Lead line: "Your projects will show here as big tiles…". No sample projects. Sidebar still present. | A compact beige card with an extra sentence about the change log, plus a second accent button, **and** dummy Needs you + dummy project on the same page. | `6c25e7a` | Empty Home is only the dashed tile. Hide Needs you and project tiles until a real project exists. |
| Dummy data | Official mockup shots use placeholder names ("Project name 1") only in the design file. The product rule is: no demo project, no dummy data in the app. | The running test app always shows "Weed and erosion check", "Project name", "Site 1", "Getting approvals · Phase 2 of 9", "Last updated date" — even when the empty card says nothing is stored yet. | `6c25e7a` | No sample cards in the product. The sun-test content was a harness, not Home. |
| Project page | Hero 320 px (200 px phone) + phase strip (9 plain-word steps) + What's next beside Map + photo timeline + folded Details. Phone bottom bar: Add photo · Mark done · Add note. Breadcrumb "‹ Home ›". | **No project page.** "Open this sample" only scrolls down and says the sample stays on one page. | Missing throughout; "Open this sample" added in `ffba19c` | Build the project page from Face's sketch. Do not ship a one-page stack. |
| Map | On the **project page**, one pin, a **Directions** button, caption "Site location." Not a top-level screen. | A top-level **Map** section (and a Map nav button) with "Map works offline — loaded from this computer." No Directions, no project context. (Canvas is blank in the browser without the Rust core; in the shell it showed a pin.) | Map section in `6c25e7a`; nav button + new caption in `ffba19c` | Put the map on the project page only, with Directions. Offline loading may stay as behavior, not as a headline on Home. |
| Photos | A Photos screen of project thumbs with a date strip; on the project page, a timeline grouped by phase (3 across laptop, 2 on phone), captions, before/after slider. | A "Photo timeline" box that says "No thumbnails yet," then, after a test tap, 500 dummy "Frame N" rows for a scroll measurement. | `6c25e7a` | Build Face's Photos screen and project timeline. Keep any scroll test out of the product UI. |
| Coming up | Its own screen: Overdue / This week / Later. "See all" goes there. | "See all" only says "No full list in this test." No Coming up screen. | `6c25e7a` (handler only) | Build the Coming up screen from the sketch. |
| Settings / Quick create / toasts | Settings (Sync, Storage, About, no disclaimer). Quick create sheet (name + Take/Choose photo + Create). Toasts with Undo. | None of these screens exist. "Add" tries to create a project in the core but does not open Face's sheet. | Missing | Build them from the sketch. |
| Wording / test chrome | Plain words. One colored main button per screen. No shorthand, no "DEMO", no disclaimer, no harness labels. | Harness labels on screen: **Measure scroll**, **Load 500 thumbnails**, **Show map pin**, **Check contrast**, **Take photo (phone only)**, **Open this sample**, plus a readout that can print JSON and "p95" results. Two or three accent buttons at once (Add, Add your first project, Take photo). HEAD also adds **Share log** (`b10b030`). | Test buttons in `6c25e7a`; several labels and the nav in `ffba19c`; Share log in `b10b030` | None of these belong in the product. If a contrast or scroll check is needed, run it off-screen. |
| Window chrome (Windows shell) | A normal full-size window; no console. | Round 1: tiny window, command window behind it, clipped title. Round 2: `ffba19c` opens 1280×800, no console, DPI-aware. This part was fixed. | Bug: `6e15771`. Fix: `ffba19c` | Keep the round-2 window behavior. It is not a look issue going forward. |
| What did match | — | White page `#FFFFFF`, card fill `#F7F7F5`, text `#191919`, "Needs you" / "See all" copy, status as word + icon, 48×48 tap targets, light mode only, no disclaimer on screen, some plain phase words ("Getting approvals", "Phase 2 of 9"). | `6c25e7a` | Keep these. They already agree with the brief. They are not enough to call the look locked. |

## Throwaway vs must follow

**Throwaway (spike only — do not carry into the real build):**

- The entire `ui/app.css` / `ui/index.html` / `ui/app.js` test screen, including the horizontal test nav
- Buttons and labels: Measure scroll, Load 500 thumbnails, Show map pin, Check contrast, Share log, Take photo (phone only), Open this sample, the JSON / p95 readout
- The invented contrast palette in `core/src/contrast.rs` test-screen tones (`#0F4C81`, `#6B3E00`, `#7A2E22`) as UI colors. The contrast *checker* can stay; the locked tokens should be the ones it checks.
- Seeded "Frame N" thumbnails and the 500-image scroll chore
- Dummy Needs you / "Project name" cards on first run
- A standalone Map screen and a standalone Photo timeline section on Home
- The "This spike keeps edits in a change log on the device" empty-state line
- Menu-does-nothing / See-all-does-nothing stubs

The Rust core, the append-only log, photo hashing, offline map tiles, and the Windows / Android shells are the point of the spike. Those can stay. The *pictures on screen* cannot.

**Must follow `LOOK.md` (and brief section 3) in the real build:**

- Exact Paper tokens and Inter type table
- Notion-like sidebar (laptop fold, phone slide-out) with search and the sync line
- Home = Needs you strip + 2-across photo tiles + dashed "+ New project"
- First run = one dashed empty tile, no dummy data, no disclaimer
- Project page: hero, 9-step phase strip, What's next, map with one pin + Directions, photo timeline, folded details
- Phone bottom bar: Add photo · Mark done · Add note
- Quick create sheet, Coming up, Photos, Settings
- One colored main button per screen; status = word + icon + color; no text on photos; solid label strips; friendly dates; plain words only; light mode only
- 48×48 tap targets; 7:1 main text (Face's pairs already pass)

## Five rules for the real-build brief

1. **Start from Face's locked files.** The visual source is `/workspace/design/reclamation/v1/index.html`, `style.css`, and `shared/*.css`. Copy those into the app and replace only the mockup `shared/app.js` with real data. Do not start from `ui/app.css`.
2. **Tokens are frozen.** Every color uses the names and hex values in `LOOK.md`. If a token must change, re-run `shared/contrast.py` and the `?audit=1` render, and have Face agree, before it ships.
3. **Screenshot-compare at every phase.** At the end of core, Windows screens, photos/map, and Android, render every screen at laptop 1440×900 and phone 390×844 and compare it to `/workspace/design/reclamation/v1/shots/`. A phase is not done if Home, the empty state, or the project page does not match the sketch in layout, type, and color.
4. **Face reviews the screens before they are called done.** Claim (or the cloud agent) does not decide that a screen is "close enough." If a screen must differ for a real-data reason, Face updates the lock first.
5. **No harness in the product.** No Measure scroll, p95, Load 500 thumbnails, sample projects, or other test labels on any screen the owner will see. Dummy data never ships. The spike UI is throwaway.

## File paths

```
/workspace/claim/drift-audit/DRIFT.md
/workspace/claim/drift-audit/metrics.json
/workspace/claim/drift-audit/side-by-side-laptop-home.png
/workspace/claim/drift-audit/side-by-side-phone-home.png
/workspace/claim/drift-audit/side-by-side-laptop-empty.png
/workspace/claim/drift-audit/side-by-side-laptop-rounds.png
/workspace/claim/drift-audit/side-by-side-phone-rounds.png
/workspace/claim/drift-audit/shots/     # Face, spike r2, and spike r1 renders
```

The owner's original round-1 Desktop screenshot was attached in chat (tiny window, hamburger, beige first-project card). This subagent could not read that private attachment; the description above follows the owner's report and the round-1 UI in `/workspace/claim/spike-r1/`.
