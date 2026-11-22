# Face · Reclamation phase 1 sign-off (Windows laptop screens) · 2026-11-21

**Overall: FIX.** 11 of 13 screens are YES at both widths. 2 screens need a one-line copy fix each. There are no layout, type, color, spacing or tap-size problems.

- Lock: `/workspace/design/reclamation/v1/` (LOOK.md, index.html, style.css, shared/, shots/), lock page https://app.notion.com/p/41f9edbe455281c59989de29b97ed122
- Build: PR https://github.com/Mordcha/reclamation/pull/2, branch `cursor/windows-v1-p1-7k2q`, head `e9b5625e9850178bad1322e4db937bf0b2d57711`. I read it through the GitHub connector and confirmed the local box checkout `/workspace/claim/spike-audit` is on the same SHA. Read-only: no comments, pushes, approvals or code changes.
- Notion Run log: https://app.notion.com/p/4209edbe45528111bf51dcfba56bbd4d
- NAS copy: smb://homenas/Grok Bot/Face/reclamation-v1-review-p1/
- Evidence: the 26 `side-by-side-*.png` files plus the 26 raw build shots in `/workspace/claim/spike-audit/evidence/p1/`. I also ran my own DOM audit at 1440×900 and 1280×800 for all 13 screens (`work/dom-audit-build.json`), plus a render of the new-project page with 5 prompts and the toast, which isn't in Claim's evidence (`work/laptop-newproject-toast-*.png`, `work/dom-audit-newproject.json`).

## Per-screen verdict

| # | Screen | 1440 | 1280 | Notes |
|---|---|---|---|---|
| 1 | Home | YES | YES | Matches v1 pixel for pixel apart from the sync line and font smoothing. At 1280 the Needs-you cards are 179 px wide and the text wraps to 3 lines without clipping. Tiles are 458 px, still 2 across. |
| 2 | Project page | YES | YES | 9 phase steps fit at 1280. Hero, strip, What's next and Map all hold. |
| 3 | Quick create | YES | YES | The name field opens focused (dark 2 px outline). That's a normal focus state; leave it. |
| 4 | Coming up | YES | YES | |
| 5 | Photos | YES | YES | 4 cards across, equal borders. |
| 6 | Settings | **FIX** | **FIX** | The About row says "Phase 1". See fix 1. The other accepted changes (no sync-folder row, real storage size) pass. |
| 7 | Home empty | YES | YES | |
| 8 | Home loading | YES | YES | |
| 9 | Home error | **FIX** | **FIX** | The body text promises syncing that isn't set up. See fix 2. |
| 10 | Home success | YES | YES | The toast sits over the Project 1 "Updated" line, same as v1. |
| 11 | Project loading | YES | YES | |
| 12 | Project error | YES | YES | |
| 13 | Project success | YES | YES* | *At 1280 the "Marked done" toast covers the Mark done button for 4 s. The build uses the v1 CSS unchanged, so this comes from the lock, not the build. Face lock note, not a build fix. |
| + | New project page (known differences 3 and 4, my render) | YES | YES* | The 5 fill-in prompts wrap to 3 rows, with equal dashed borders, 48 px tall and 15 px+ text, and nothing clipped (`05-PASS-five-prompts-1280.png`). *The "Project created" toast covers Mark done at 1280 (`04-NOTE-…`). Same lock note as #13. |

## Fix list (builder-ready, copy only)

1. **Settings, both widths, About card, `ui/shared/app.js:343`.** Replace `Phase 1` with the app version, e.g. `Version 0.1.0` (from the crate version). **Why:** in this app "Phase" always means the project's phase ("Phase 5 of 9"), so "Reclamation · Phase 1" reads as a project phase. The lock shows a version in this row (LOOK.md §6 Settings: "Sync, Storage on this device, About"; v1 shot shows "Version number"), and §5 asks for plain words. Crop: `02-FIX-settings-about-phase1-1280.png`.
2. **Home error, both widths, notice body, `ui/shared/app.js:223`.** Cut "and will sync when the connection is back", so it reads "The project list on this device did not open. Nothing was lost. Your changes are kept on this device." Put the sync clause back once sync is wired. **Why:** the sidebar on the same screen says "Not set up yet / Sync will be set up later", so the body makes a promise the app can't keep. That's a status mismatch, and LOOK.md §5 says status must be stated plainly. Crop: `03-FIX-home-error-sync-copy-1280.png`.

Nothing else needs to change for sign-off. Don't touch the CSS.

## Code drift (PR `ui/` vs lock)

| File | Result |
|---|---|
| `style.css`, `shared/base.css`, `shared/layout.css` | **Byte-identical** to the lock. |
| `index.html` | 2 changes: `<title>` is now `Reclamation` (fine), and the `fonts/inter.css` link is added before base.css (expected). |
| `fonts/` (new) | `inter-500/600/700/800.woff2` are Inter v4.001 static (name table checked) with `OFL.txt`. `inter.css` declares 4 `@font-face` blocks at the LOOK weights. `dist/reclamation-windows-p1/ui` is identical to `ui/`. WebView2 serves it over `https://reclamation.local` from the copied `data/` folder. |
| `shared/app.js` | **Fully rewritten** (868 lines vs the mockup's 254 dense lines), which LOOK.md allows ("mockup click logic only; rewrite it for real data"). On-screen text on all 13 screens matches v1 word for word except the known sync line, the Settings sync-folder row, storage "Under 1 KB on this device" and About "Phase 1" (fix 1). Diff: `work/v1-screen-text.json` vs `work/dom-audit-build.json`. |
| Drift that isn't in the evidence (not reviewed, needs a shot before it counts) | (a) The map draws offline USGS tiles on a canvas once a pin is set, with a hard-coded pin `#8E2A17` (matches `--late`), and changes the caption to "U.S. Geological Survey". (b) Real JPEGs replace the drawn tile and hero art. (c) Edit forms and prompt sheets with new copy ("Who manages this land", "Year, month, day. For example 2026-12-14.", "Saved as you type it. Nothing is calculated.", "Type a latitude and a longitude, like 39.74, -105.00."). (d) Search with no results: "No projects match." (e) Empty photo timeline: "Photos you add will show here, grouped by phase." |
| Dates | `core/src/view.rs` builds "Due Mon, Dec 14", "in 3 weeks" and "2 days overdue", which matches LOOK.md §7. |

## Checks run

- **Viewed all 26 side-by-sides and 26 raw shots** at full size, with zoomed crops (ImageMagick isn't on the box, so I used Pillow) on the sidebar, brand, sync line, quick create and Settings.
- **Pixel diff v1 vs build at 1440:** apart from the known differences, the only changed pixels are font-smoothing fringes. Layout boxes match to the pixel.
- **DOM audit at 1440 and 1280, all 13 screens:** main text min **7.44:1** (need 7:1), secondary text min **8.26:1**, smallest text **15 px**, **0** tap targets under 48×48, **0** clipped or overflowing text, **no** sideways scroll (doc width = viewport), sidebar **272 px** at both widths, tiles 538 px at 1440 and 458 px at 1280 (2 across), Needs-you 5 across (211 and 179 px).
- **Known differences:** "Not set up yet" is word + icon at 7.68:1 (accent on sidebar). Settings without the sync-folder row keeps its spacing. The project-page toast and the 5 prompts both pass type, spacing, contrast, 48 px and plain words.
- **Inter actually renders:** `document.fonts` shows Inter 500/600/700/800 = `loaded`, and all 4 woff2 files were requested. With `ui/fonts` blocked, the faces go to `error` and the render changes (`01-inter-renders.png`). Glyph shapes in the build match the v1 shots (R, a, g, t, digits).
- **face-stills-qa (applicable items):** copy complete PASS (no fragments, no DEMO text, no disclaimer, no agency shorthand). Nothing clipped PASS. No labels over photos PASS. Sibling borders equal PASS (Needs-you cards, tiles, phase steps, prompt buttons, Photos cards). Charts N/A. Pack md5 discipline N/A (no Face stills changed; the lock shots are untouched). `face-predelivery-check.py` N/A: this review delivers evidence crops, not a regenerated look asset.

## Caveat

Claim's shots and mine come from Linux headless Chrome serving `ui/`, not from WebView2 on a real Windows PC. The Windows window shell can't run on the box. WebView2 is Chromium, so the layout should hold. Inter is bundled, so the missing system Inter on Windows doesn't matter. One check on a real Windows PC at 1280×800, at 100% and 125% scaling, is still worth doing before release.

## Non-blocking notes (no action needed for sign-off)

- **Lock note (Face):** at 1280×800 the bottom-center toast covers the What's next "Mark done" button for 4 s. The CSS is v1's, unchanged. If the owner wants this changed, it's a Face lock patch, not a builder fix.
- The "Not set up yet" sync status reuses the calendar icon that LOOK.md assigns to "This week". It meets the word + icon rule, and the lock doesn't define an icon for this new state. The `info` icon in the same map would be a closer fit whenever the builder next touches the sync line.
- On a new project, the Map card shows the placeholder pin before a location is set. That's the lock's placeholder, and the caption explains it.

## Leave alone

Sidebar (272 px, nav, project thumbs, selected row bar), top bar and the single "+ New project" main button, the Needs-you strip and how it wraps at 1280, 2-across tiles with the solid strip label, the progress bar, status word + icon pairs and their colors, the phase steps, What's next / Map split, dashed fill-in prompts, quick-create sheet, error/loading/empty states (apart from fix 2), toast styling, all three Face stylesheets byte-for-byte, the bundled Inter at 500/600/700/800, and the friendly date strings in core.

## Files

- `REVIEW.md` (this file)
- `01-inter-renders.png`, `02-FIX-settings-about-phase1-1280.png`, `03-FIX-home-error-sync-copy-1280.png`, `04-NOTE-toast-over-main-button-1280.png`, `05-PASS-five-prompts-1280.png`, `06-PASS-sync-line.png`
- `work/` holds the audit scripts (`audit.js`, `run.mjs`, `run2.mjs`, which are copies of Claim's `tools/p1-shots.mjs` with the screenshots swapped for measurement), the JSON results, the new-project renders and `crop.py`.

---

# Round 2 · 2026-11-21 (PR head b4eaeca)

**Overall: FIX.** Both Round 1 fixes are in and pass at both widths. The other 11 screens are unchanged. 4 of the 9 new states pass, apart from fix R2-3, which shows behind them all. The new states turned up 4 new copy/state fixes, R2-1 to R2-4. None of them are about layout, type, color, spacing or tap size.

**What I checked.** I read commits 7920a24, 852f17e, 1d46f8c and b4eaeca through the GitHub connector, and they match the local checkout at b4eaeca. Code changes since e9b5625:
- `core/src/core.rs`: VERSION now comes from the crate version.
- `ui/shared/app.js` (copied unchanged to `dist/.../ui`):
  - About shows `Version <n>`.
  - The error notice is shortened.
  - The hero now uses the stored photo fingerprint (`hero_sha`).
  - There's a tile hook for the screenshot fixture only.
  - The fixture guard on `paintMapIfNeeded` was removed, so the map paints in shots. That doesn't affect the real app.
- `tools/`: changes to the shot scripts.

`ui/style.css`, `shared/base.css`, `shared/layout.css`, `index.html` and `fonts/` are **unchanged** (`git diff --quiet` passes). Nothing else drifted.

## Round 1 fixes

| Fix | 1440 | 1280 | Proof |
|---|---|---|---|
| 1 · Settings About shows "Version 0.1.0" | YES | YES | `app.js:352-356`, `core.rs:19`. Pixels: `round2/R2-01-PASS-settings-version.png` |
| 2 · Home error ends "Your changes are kept on this device." | YES | YES | `app.js:235`. Pixels: `round2/R2-02-PASS-home-error-copy.png` |

## The other 11 screens

The 22 evidence PNGs are byte-identical to e9b5625, but Claim didn't re-render them, so a hash match alone proves nothing about the new code. I re-rendered all 13 screens from the b4eaeca `ui/` at both widths (`round2/work/dom-audit-13-at-b4eaeca.json`):
- **Text:** on-screen text matches Round 1 exactly, except the two fixed lines.
- **Measurements:** contrast, font sizes, tap count, sidebar width, tile sizes and Needs-you sizes are identical.
- **Pixels:** my renders match Claim's evidence, with 0 to 20 changed pixels per screen, which is the loading shimmer and the cursor blink.

**All 11 are YES at both widths.**

## New states (the `extra-*` shots, 1440 and 1280)

Measured in the browser for every state at both widths (`round2/work/dom-audit-extra.json`):
- main text at least **7.44:1** and secondary at least **8.26:1** (placeholder text is #45443F, 9.76:1)
- smallest text 15 px
- **0** tap targets under 48 px (all fields 48 px tall)
- 0 clipped, no sideways scroll
- every form label is tied to its field and sits 29 px above it
- no text on photos: the hero, timeline thumbs and before/after all keep the solid strip labels

| State | 1440 | 1280 | Verdict detail |
|---|---|---|---|
| Map tiles | **FIX** | **FIX** | R2-1 map caption. R2-3 shows behind it (What's next). Tiles, pin and card layout pass. |
| Project with real photos | **FIX** | **FIX** | R2-3 (What's next says "On track" and "Add a date"). Photo checks pass: photos are 2:1, labels sit on strips, the date strip and "Add caption" are 48 px, and the before/after slider is 48 px. |
| Empty photo timeline | **FIX** | **FIX** | R2-3. The empty line "Photos you add will show here, grouped by phase." passes. |
| Empty search | YES | YES | "No projects match." in secondary text, 8.72:1. The clear (×) button is 48 px. |
| Form · Approval | **FIX** | **FIX** | R2-2 ("Permit to drill" and "2026-12-14" placeholders) |
| Form · Cleanup bond | **FIX** | **FIX** | R2-4 (the hint line) |
| Form · Person or machine | **FIX** | **FIX** | R2-2 ("Operator" placeholder) |
| Form · Note | YES | YES | "Write a note" reads as an instruction |
| Form · Location | **FIX** | **FIX** | R2-2 ("39.74, -105.00" placeholder) |

I judged the forms on the sheet only. The project page behind them has R2-3, which I count once against the project states above.

**Correction to Round 1:** the "New project page" row I passed in Round 1 used placeholder fixture text. The real build shows the R2-3 state there, so that row is now **FIX (R2-3)**.

## Fix list, Round 2 (builder-ready, copy/state only, no CSS)

1. **R2-1 · Map caption, both widths, project page Map card (`app.js:836-837`).** Once tiles paint, the line under "Site location" is replaced with "U.S. Geological Survey", so it reads as if the site *is* the USGS. Keep the location line ("Tap the map to move the pin"). Show the source as its own secondary line: **"Map: U.S. Geological Survey"**. **Rule:** LOOK.md §4 Map card caption ("Site location") and §5 plain words. Crop: `round2/R2-03-FIX-map-caption.png`.
2. **R2-2 · Example placeholders look typed, both widths, Approval / Person or machine / Location forms, plus the Key dates form (`app.js:386, 391, 397, 400`).** Placeholders render in #45443F, because LOOK.md §8 bans light-gray text, so example values look like entries the user already made. Approval also looks like it already has a date. Make every example read as one:
   - `Permit to drill` → **`For example, Permit to drill`**
   - `Operator` → **`For example, Operator`**
   - `39.74, -105.00` → **`For example, 39.74, -105.00`**
   - `2026-12-14` → **`Year, month, day`** (the hint line under the field already gives the example)
   - Key dates `Next study due` → **`For example, Next study due`**

   **Rule:** LOOK.md §5 plain words and §8 no light-gray text. Follow v1's instruction-style placeholder ("Type a name"). Crop: `round2/R2-04-FIX-form-placeholders.png`.
3. **R2-3 · Undated What's next, both widths, project page (`app.js:301-303`, same text on the home tile at `app.js:204`).** When the next item has no date, the card shows the status **"On track"** and the big date slot reads **"Add a date"**, which isn't a button. Two changes:
   - Show **"No date yet"** in the date slot. That's the wording core already uses for undated Needs-you cards (`view.rs:144`).
   - Leave the status label out while there's no date, either in `app.js:303` or by having core send no status for undated items (`view.rs:~410`).

   **Rule:** LOOK.md §5. A status word must be true, and "On track" with nothing scheduled isn't. LOOK.md §4 says the big date shows a date, not an instruction. Crop: `round2/R2-05-FIX-no-date-whats-next.png`.
4. **R2-4 · Bond hint, both widths, Cleanup bond form (`app.js:394`).** "Saved as you type it. Nothing is calculated." sounds like autosave, but the sheet has a Save button. Change it to **"Kept exactly as you type it. Nothing is calculated."** **Rule:** LOOK.md §5 plain words, and the §8 "no bond math" intent is kept.

## Not reviewed (no evidence yet)

The Land manager and Key dates forms aren't in the shots (R2-2 still applies to Key dates in code). The validation error lines ("Use a date like 2026-12-14.", "Type a latitude and a longitude, like 39.74, -105.00.") aren't shown either.

## Non-blocking notes (no action needed for sign-off)

- The extras at 1280 were shot at 1280×900, not 1280×800. The layout doesn't depend on height, so the result stands.
- The Note field is one line (48 px). It's fine for phase 1, though longer notes may want a multi-line field later.
- The sheet titles mix nouns and a verb ("Approval", "Cleanup bond" vs "Add a note"). Low.
- Before a location is set, the Map card still shows the placeholder pin (the lock's placeholder; same as Round 1).
- The Round 1 lock note (the toast covers Mark done at 1280) still stands. It's Face's, not the builder's.

## Leave alone (added in Round 2)

Map tiles at a single zoom with the `--late` pin, photo strips and "Add caption", the before/after strip labels and 48 px slider, the empty-search line, the empty-timeline line, labels above fields at 29 px, 48 px fields, the Cancel + one main Save per sheet, the Location hint "Two numbers, separated by a comma.", and the bond "Nothing is calculated" promise.

## Round 2 files

`round2/R2-01-PASS-settings-version.png`, `R2-02-PASS-home-error-copy.png`, `R2-03-FIX-map-caption.png`, `R2-04-FIX-form-placeholders.png`, `R2-05-FIX-no-date-whats-next.png`, and `round2/work/` (`dom-audit-extra.json`, `dom-audit-13-at-b4eaeca.json`, `run-extra.mjs`, `run-head.mjs`, `audit2.js`).

---

# Round 3 · final full pass · 2026-11-21 (PR head 14c0e31)

**Overall: FIX, 2 items.** The four Round 2 fixes are in, word for word. Nothing else drifted. The 13 base screens are unchanged. Everything else I rendered and measured passes, except two real problems:
- **R3-1:** the new form warning breaks the "status is a word plus an icon" rule.
- **R3-2:** the main "Mark done" button shows when there's nothing to mark.

This is the complete list. I'm not holding anything back for a later round.

## Diff b4eaeca..14c0e31 (GitHub connector + local checkout)

| Commit | Files | Finding |
|---|---|---|
| 5b19d80 | `ui/shared/app.js` | The 4 R2 fixes, wording matches what I specified (below) |
| 94cafbf | `ui/shared/app.js` | `showSheetError()` adds the warning under the fields without re-rendering, so typed values are kept. Reviewed below. |
| f7ba5e4 | `evidence/p1/*`, `tools/p1-extra-shots.mjs` | Shots and the shot tool only |
| 14c0e31 | `dist/.../ui/shared/app.js` | Byte-identical copy of `ui/` (`diff -r` is clean). The exe is unchanged, which is fine because the core didn't change. |

`ui/style.css`, `shared/base.css`, `shared/layout.css`, `index.html` and `fonts/` are **unchanged** (`git diff --quiet b4eaeca HEAD` passes). No other drift.

**R2 wording check:**
- **R2-1:** the map card now reads "Site location / Tap the map to move the pin / **Map: U.S. Geological Survey**", with the credit as its own line (`app.js:856-864`). ✔
- **R2-2:** the placeholders now read:
  - "For example, Permit to drill"
  - "For example, Operator"
  - "For example, 39.74, -105.00"
  - "For example, Next study due"
  - "Year, month, day" on both date fields (`app.js:393-407`) ✔
- **R2-3:** with no date, "No date yet" shows and the status is left out, on both the home tile and What's next (`scheduled()`, `app.js:203-215, 304-312`). ✔
- **R2-4:** the bond hint reads "Kept exactly as you type it. Nothing is calculated." ✔

## Renders and measurements (from 14c0e31, 1440×900 and 1280×800)

- **13 base screens** (`round3/work/dom-audit-13-at-14c0e31.json`): text and every measurement are identical to b4eaeca, so all **YES**.
- **All new states**, measured in Claim's shots and in my renders, which match Claim's pixel for pixel (0 changed pixels on every comparable shot). I also rendered Empty search, the Note form, the Note / Person / Approval errors, a Home tile with a real photo, and Photos with a real photo (`round3/work/face-*.png`). Results:
  - main text at least **7.68:1**, secondary at least 8.26:1, smallest text 15 px
  - **0** tap targets under 48 px, 0 clipped, no sideways scroll
  - every label is tied to its field and sits 29 px above it, all fields are 48 px
  - no text on photos (hero, tiles, thumbs, Photos cards all use solid strips)

## 94cafbf warning review

| Check | Result |
|---|---|
| Typed values kept | PASS ("north of town" and "tomorrow" stay in place) |
| Doesn't cover fields | PASS (it sits in the flow between the hint and the buttons) |
| Plainly worded | PASS ("Type a name.", "Type a latitude and a longitude, like 39.74, -105.00.", "Use a date like 2026-12-14.", "Write a note.", "Type a role or a name.", "Type the approval name.") |
| Contrast | 9.10:1 (#45443F on card) |
| **Status as word + icon** | **FAIL**: it's plain secondary text with no icon and no `--late` color, styled exactly like the hint line above it. In the date and location forms the hint and the warning look the same, so the user can't tell which line is the problem. |

## Verdict per screen and state

| Screen / state | 1440 | 1280 | Note |
|---|---|---|---|
| 13 base screens (incl. Settings and Home error fixes) | YES | YES | Unchanged at 14c0e31 |
| Map tiles | **FIX** | **FIX** | R3-2. The map caption (R2-1) passes. |
| Project with real photos | **FIX** | **FIX** | R3-2. The photos and No date yet pass. |
| Empty photo timeline | **FIX** | **FIX** | R3-2 |
| New project | **FIX** | **FIX** | R3-2 |
| Home, project with no date | YES | YES | "No date yet", no status |
| Home tile / Photos with real photo (my render) | YES | YES | |
| Empty search (my render) | YES | YES | |
| Form · Approval | YES | YES | |
| Form · Cleanup bond | YES | YES | |
| Form · Person or machine | YES | YES | |
| Form · Location | YES | YES | |
| Form · Land manager | YES | YES | "Who manages this land" reads as a question |
| Form · Key date | YES | YES | |
| Form · Note (my render) | YES | YES | |
| Form error · name | **FIX** | **FIX** | R3-1 |
| Form error · location | **FIX** | **FIX** | R3-1 |
| Form error · date | **FIX** | **FIX** | R3-1 |
| Form error · note / person / approval (my render) | **FIX** | **FIX** | R3-1 |

I judged the forms on the sheet. The project page behind them has R3-2, counted once above.

## Fix list, Round 3 (builder-ready, no CSS)

1. **R3-1 · Form warning, both widths, all sheets (`app.js:372` and `showSheetError`, `app.js:472-486`).** Render the warning the same way as the app's existing error notice. At line 372, use `` `<div class="notice" role="alert" data-sheet-error>${status('late', sheetError)}</div>` ``. In `showSheetError`, create a `div` with `class="notice"` and `role="alert"`, and set `note.innerHTML = status('late', message)` (the message is already escaped by `status()`). Keep the place it's inserted (above `.end`) and keep the typed values as they are now. **Rule:** LOOK.md §5, "Status is always a word plus an icon, never color alone", and errors use `--late` with the warning triangle. I prototyped this in a scratch copy with the existing `.notice` / `.status` CSS and no CSS change:
   - 7.85:1 contrast
   - nothing covered, no clipping, no sideways scroll
   - typed values kept
   - it wraps cleanly at 1280

   Crop: `round3/R3-04-FIX-form-warning.png`. Data: `round3/work/dom-audit-R3-1-prototype.json`.
2. **R3-2 · "Mark done" with nothing to mark, both widths, project page What's next (`app.js:312`).** When the project has no `next_todo`, the screen's only main button says "Mark done", and tapping it shows "Nothing to mark done yet" (`app.js:653-654`). That makes the button a false statement. Render the button only when `p.next_todo` exists. The "Fill in when you're ready" prompts stay as they are. **Rule:** LOOK.md §4 (What's next: "main 'Mark done' button" for the next item) and §5 plain words. A main button must do what it says. Note for the screenshot tool: the base fixture has `next_todo: null` on dated projects, so give those fixture projects a `next_todo` or the base shots will lose the button. Crop: `round3/R3-05-FIX-mark-done-no-item.png`.

Once both are in, every screen and state above is YES.

## Non-blocking (not a LOOK break, no action needed)

- `evidence/p1/extra-form-notes*.png` and `extra-search-empty*.png` are leftovers from Round 2. I re-rendered both states from 14c0e31 and they pass.
- The Round 1 lock note still stands: at 1280 the toast covers Mark done for 4 s. That's Face's to fix in the lock, not the builder's.
- All renders are Linux headless Chrome. A one-time check on a real Windows PC is still worth doing.

## Round 3 files

`round3/R3-01-PASS-map-caption.png`, `R3-02-PASS-no-date.png`, `R3-03-PASS-form-wording.png`, `R3-04-FIX-form-warning.png`, `R3-05-FIX-mark-done-no-item.png`, and `round3/work/` (audit JSON, my extra renders, scripts).

## Final sign-off (Face, 2026-11-21 5:45 PM MT)

**YES at 14c0e31.** The owner asked to stop polishing ("perfect is the enemy of good"), so R3-1 and R3-2 are now non-blocking follow-ups, not blockers. Review closed.
