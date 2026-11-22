# Face · Reclamation phase-change sign-off (FGS-3) · 2026-11-21

PR https://github.com/Mordcha/reclamation/pull/3 · branch `cursor/phase-change-4m8d` · head **2ef848d** · base 14c0e31 · open, not merged. I stayed read-only: no PR comments, pushes, code changes or bot messages.
The bar is the owner's (Nov 21): one pass, default YES. A FIX is only for false or misleading text, a broken screen, main text under 7:1, or a tap target under 48 px.

**Verdict: FIX, one text line.** Everything else is YES.

## Diff 14c0e31..2ef848d (GitHub connector + local checkout)

- **Files:** 20, all of them `core/tests/phase1.rs`, `ui/shared/app.js`, a byte-identical dist copy of app.js, `tools/phase-shots.mjs`, and 16 PNGs in `evidence/phase/`.
- **No CSS, `index.html` or font change** (`git diff --quiet` passes on `style.css`, `shared/base.css`, `shared/layout.css`, `index.html` and `fonts/`). The feature reuses `.phases`, `.sheet`, `.toast` with Undo, and `.notice`.
- **R3-1 is in:** `sheetNotice()` renders `<div class="notice" role="alert" data-sheet-error>${status('late', message)}</div>`, used by `sheetHtml` and `showSheetError`, and typed values are still kept.
- **R3-2 is in:** Mark done only renders when `p.mark_done` is true. The core sets `mark_done` exactly when a dated to-do exists, the same condition as `next_todo` (`core/src/view.rs` `next_item`).

## What I checked

- **The 16 shots:** I looked at every one at full size. Re-rendering them from 2ef848d gives the same layout, differing only in text anti-aliasing (max channel difference 61).
- **My interactive renders at both sizes:**
  - clicking a step, then the confirm sheet, then Confirm, then the toast with Undo
  - Tab plus Enter on a step
  - a long project name moving from Bond release back to Planning
  - Mark done showing on a dated to-do
  - a form error

  Files: `work/m-*.png` and `work/dom-measure-2ef848d.json`.
- **Tap sizes:**
  - phase steps are 117×90 at 1440 and 100×90 at 1280
  - Cancel is 94×48, "Move to …" is about 200×48, the close X is 48×48, Undo is 81×48
  - nothing is under 48 px
- **Contrast:**
  - main text is at least 7.44:1. That's the `--done` status word, "Moved to Building" / "On track", on `--card`; it's locked CSS and over 7:1.
  - secondary text is at least 8.26:1, and the smallest text is 15 px
  - nothing is clipped and there's no sideways scroll
- **Keyboard:** each step is a keyboard target named "Phase N of 9, Name[, current]". Enter opens the sheet, and focus lands on the main "Move to …" button.
- **Phase words:** these are exactly LOOK.md's nine names.
- **Toast and Undo text:**
  - "Moved to [Phase]" is true: Confirm writes one phase line.
  - Undo is true: it writes a second line back to the old phase, and the core test confirms the log keeps both lines after a rebuild.

## Verdict per state (1440 / 1280)

| State | 1440 | 1280 |
|---|---|---|
| Before (strip as targets) | YES | YES |
| Confirm forward | YES | YES |
| Confirm back, one step | YES | YES |
| Confirm back, more than one step (my render) | **FIX** | **FIX** |
| After + toast/Undo | YES | YES |
| Home after | YES | YES |
| Last phase | YES | YES |
| No next item (no Mark done, R3-2) | YES | YES |
| Form warning (R3-1 notice) | YES | YES |

## Fix

1. **"This moves the project back a step." is false for moves of more than one phase** (`app.js`, `sheetHtml`, `sheet === 'move'`). The sheet shows the same line for any backward move, so moving Bond release to Planning, which is 8 phases back, says "back a step". Change the text to **"This moves the project back to an earlier phase."** Crop: `P-01-FIX-back-a-step-8-phases.png`.

## Non-blocking notes

- **Close X wraps:** in the back sheets, the title is long enough that the close X wraps to its own line under the title, because `.card-h` has `flex-wrap`. The X still works at 48 px and covers nothing, it just looks out of place. Crop: `P-02-note-close-wraps.png`.
- **Failed Undo is silent:** Undo doesn't check whether the write went through. If it fails, nothing says so, and the screen refreshes to the moved phase.
- **Known carry-over (not counted):** the toast overlaps What's next (the date at 1280, a fill prompt at 1440). It comes from the locked CSS.
