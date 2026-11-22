# Reclamation LOOK v1 — Roomy tiles · Paper (LOCKED 2026-11-21)

**Owner pick:** Roomy tiles layout + Paper palette, picked live in Claim's chat at 8:15 AM MT on Nov 21, 2026 (relayed by Claim · Reclamation).
**Replaces Basin Board v0** (`/workspace/reclamation/v0/face-look.md`, now marked SUPERSEDED). Do not build from Basin Board.
**Builder note:** the app's screens are plain HTML/CSS drawn by the system web engine, so this mockup carries over directly.
Use `index.html`, `style.css` and `shared/*.css` as the reference; `shared/app.js` is mockup click logic only (rewrite it for real data).
**Light mode only.** Every color has a role name, so a dark version can be added later.

- Mockup: `/workspace/design/reclamation/v1/index.html` (Mockup button bottom right switches state; `?state=default|empty|loading|error|success`; `#home`, `#project/2`, `#coming`, `#photos`, `#settings`, `#new`)
- Shots: `/workspace/design/reclamation/v1/shots/` (26 Paper PNGs, laptop 1440x900 + phone 390x844, every screen and state). `_alt-not-chosen/` = High Desert reference, NOT chosen.
- Brief: https://app.notion.com/p/41f9edbe455281e9947cd64f959fc90d · r1 Run log: https://app.notion.com/p/41f9edbe4552812990d2c29cf83c5ff0

## 1. Palette tokens (Paper)

| Token | Hex | Use |
| --- | --- | --- |
| `--page` | `#FFFFFF` | Page background |
| `--card` | `#F7F7F5` | Cards, tiles, panels |
| `--side` | `#F3F2EF` | Sidebar |
| `--strip` | `#EDECE8` | Solid label strip under photos |
| `--text` | `#191919` | Main text |
| `--sec` | `#45443F` | Secondary text |
| `--accent` | `#124E83` | Main button, links, current item bar, progress fill |
| `--onaccent` | `#FFFFFF` | Text on main button |
| `--accentsoft` | `#E6EEF6` | Selected sidebar item / current phase |
| `--soon` | `#6B4600` | Due soon status |
| `--late` | `#8E2A17` | Overdue status, error borders |
| `--done` | `#1D5C33` | Done / On track / Synced status, success borders |
| `--info` | `#124E83` | This week / In progress status |
| `--line` | `#8A8883` | Borders, input outlines, empty-tile dashes (3:1 min) |
| `--hair` | `#D9D8D4` | Decorative dividers only, never carries meaning |

One colored main button per screen. Photos carry the rest of the color.

### Designed pairs (WCAG 2.2, `shared/contrast.py`)

| Pair | Colors | Ratio | Needs |
| --- | --- | --- | --- |
| Main text on page | `#191919` on `#FFFFFF` | 17.58:1 | 7.0:1 |
| Main text on card | `#191919` on `#F7F7F5` | 16.39:1 | 7.0:1 |
| Main text on sidebar | `#191919` on `#F3F2EF` | 15.70:1 | 7.0:1 |
| Main text on photo label strip | `#191919` on `#EDECE8` | 14.87:1 | 7.0:1 |
| Main text on selected item | `#191919` on `#E6EEF6` | 15.01:1 | 7.0:1 |
| Button label on main button | `#FFFFFF` on `#124E83` | 8.60:1 | 7.0:1 |
| Link / accent text on page | `#124E83` on `#FFFFFF` | 8.60:1 | 7.0:1 |
| Accent text on card | `#124E83` on `#F7F7F5` | 8.01:1 | 7.0:1 |
| Secondary text on page | `#45443F` on `#FFFFFF` | 9.76:1 | 7.0:1 |
| Secondary text on card | `#45443F` on `#F7F7F5` | 9.10:1 | 7.0:1 |
| Secondary text on sidebar | `#45443F` on `#F3F2EF` | 8.72:1 | 7.0:1 |
| Secondary text on strip | `#45443F` on `#EDECE8` | 8.26:1 | 7.0:1 |
| Status Due soon on card | `#6B4600` on `#F7F7F5` | 7.83:1 | 7.0:1 |
| Status Overdue on card | `#8E2A17` on `#F7F7F5` | 7.85:1 | 7.0:1 |
| Status Done on card | `#1D5C33` on `#F7F7F5` | 7.44:1 | 7.0:1 |
| Status Due soon on page | `#6B4600` on `#FFFFFF` | 8.40:1 | 7.0:1 |
| Status Overdue on page | `#8E2A17` on `#FFFFFF` | 8.42:1 | 7.0:1 |
| Status Done on page | `#1D5C33` on `#FFFFFF` | 7.98:1 | 7.0:1 |
| Status In progress on card | `#124E83` on `#F7F7F5` | 8.01:1 | 7.0:1 |
| Secondary text on selected item | `#45443F` on `#E6EEF6` | 8.33:1 | 7.0:1 |
| Accent text on selected item | `#124E83` on `#E6EEF6` | 7.34:1 | 7.0:1 |
| Accent text on sidebar | `#124E83` on `#F3F2EF` | 7.68:1 | 7.0:1 |
| Borders and input outlines on card | `#8A8883` on `#F7F7F5` | 3.30:1 | 3.0:1 |
| Borders on page | `#8A8883` on `#FFFFFF` | 3.54:1 | 3.0:1 |

Rule: status colors (`soon`, `late`, `done`, `info`) go only on `page` or `card`, never on the photo strip.

### Measured on the rendered v1 screens (lowest across all 26)

Main text min **7.13:1** (need 7:1). Secondary text min **8.26:1** (need 4.5:1; it also clears 7:1).

| Text on background | Lowest measured |
| --- | --- |
| rgb(29, 92, 51) on rgb(243, 242, 239) | 7.13:1 |
| rgb(29, 92, 51) on rgb(247, 247, 245) | 7.44:1 |
| rgb(142, 42, 23) on rgb(243, 242, 239) | 7.52:1 |
| rgb(18, 78, 131) on rgb(243, 242, 239) | 7.68:1 |
| rgb(107, 70, 0) on rgb(247, 247, 245) | 7.83:1 |
| rgb(142, 42, 23) on rgb(247, 247, 245) | 7.85:1 |
| rgb(18, 78, 131) on rgb(247, 247, 245) | 8.01:1 |
| rgb(69, 68, 63) on rgb(237, 236, 232) (secondary) | 8.26:1 |
| rgb(255, 255, 255) on rgb(18, 78, 131) | 8.60:1 |
| rgb(18, 78, 131) on rgb(255, 255, 255) | 8.60:1 |
| rgb(69, 68, 63) on rgb(243, 242, 239) | 8.72:1 |
| rgb(69, 68, 63) on rgb(243, 242, 239) (secondary) | 8.72:1 |
| rgb(69, 68, 63) on rgb(247, 247, 245) (secondary) | 9.10:1 |
| rgb(69, 68, 63) on rgb(247, 247, 245) | 9.10:1 |
| rgb(69, 68, 63) on rgb(255, 255, 255) (secondary) | 9.76:1 |
| rgb(25, 25, 25) on rgb(237, 236, 232) | 14.87:1 |
| rgb(25, 25, 25) on rgb(230, 238, 246) | 15.01:1 |
| rgb(25, 25, 25) on rgb(243, 242, 239) | 15.70:1 |
| rgb(25, 25, 25) on rgb(247, 247, 245) | 16.39:1 |
| rgb(25, 25, 25) on rgb(255, 255, 255) | 17.58:1 |

## 2. Type (Inter)

Inter, fallback "Segoe UI", system-ui, sans-serif. Weight 500 for body, 600 for buttons and nav, 700 for headings and status words, 800 for the big date and brand. No thin or light weights.

| Use | Laptop | Phone |
| --- | --- | --- |
| Page title (h1) | 30 px / 700 | 24 px |
| Project name on project page | 26 px | 24 px |
| Tile title | 22 px | 22 px |
| Card heading (h2), Needs you heading | 20 px | 20 px |
| Key date (What's next) | 32 px / 800 | 30 px |
| Tile due value | 20 px / 700 | 20 px |
| Body | 16 px | 17 px |
| Smallest label (phase steps, sync line, updated line) | 15 px | 15 px |

Line height 1.45 body, 1.2 headings. Nothing under 15 px anywhere.

## 3. Spacing and shape

- Page padding 32 px laptop (top bar 18 px top), 16 px phone. Content max width 1200 px.
- Gap between sections 24 px laptop, 18 px phone. Tile grid gap 28 px laptop, 16 px phone. Needs you card gap 12 px.
- Card padding 20 px (16 px phone). Radius 14 px for tiles, cards, hero; 10-12 px for buttons, inputs, Needs you cards, photo thumbs.
- Borders 2 px `--hair` on sibling cards (all equal); 2 px `--line` on buttons and inputs. Dividers 1 px `--hair`.

## 4. Components

**Sidebar (Notion-like):** 272 px wide, `--side` background, 1 px `--hair` right edge. Top: brand "Reclamation" (18 px/800) + Fold button. Search box (48 px). Nav: Home · Coming up · Photos · Settings (48 px rows, icon + word). "Projects" label, then each project with a 32 px photo thumb and name, then "+ New project" in accent. Sync line pinned at the bottom: status word + icon ("Synced" / "Offline") with "Last synced time" under it. Selected row = `--accentsoft` fill + 4 px accent bar on the left. Folds to a 76 px icon rail (icons only, tooltips, Search icon opens the sidebar). Phone: slide-out menu 300 px from the ☰ button, with a dimmed backdrop and a Close button.

**Top bar:** page title left; on project pages a "‹ Home ›" breadcrumb before the name. Home shows the one main button "+ New project" (phone: 48 px "+" only, labeled "New project" for screen readers).

**Needs you strip (Home):** heading + "See all" (goes to Coming up). Up to 5 cards in one row on laptop (2 across under 1100 px; on phone a sideways swipe row, 78% card width). Each card: status word + icon on top, task in bold, "Project name · date" in secondary. Sorted overdue first, then this week. Tap opens the project.

**Project tile (Home):** 2 across on laptop, 1 on phone. Photo 2:1 on top (no text on it). Solid `--strip` label: project name 22 px + site in secondary. Body: phase name bold + "· Phase N of 9" + progress bar (10 px, 2 px `--line` border, accent fill). Then the phase-aware next item ("Approval needed by" / date) with the status word + icon on the right, then "Updated: date" 15 px. Whole tile is one tap target. After the project tiles comes the "+ New project" tile (dashed `--line` border, accent text).

**Project page:** hero photo 320 px (200 px phone) with a solid strip under it: name, site and updated date, phase name and "Phase N of 9" on the right. Then the 9 phase steps (Planning, Getting approvals, Building, Running, Early cleanup, Closing earthwork, Final reseeding, Watching regrowth, Bond release): past = check, current = pin with `--accentsoft` + accent border, future = empty circle. On phone they scroll sideways and start at the current step. Then two columns (1.25fr / 1fr): **What's next** card (status, task, big date, time left, main "Mark done" button, then "Fill in when you're ready" dashed prompt buttons) beside the **Map** card (one pin, "Directions" button, "Site location" caption). Then **Photo timeline** (grouped by phase, 3 thumbs per row on laptop and 2 on phone, each with a "Photo date" strip and "Add caption"; "Add photo" button; before/after slider max 760 px with a 48 px range control and Before / After labels on a strip below). Then **Details** folded sections: Approvals (open by default), Cleanup bond, People and equipment, Notes, each with an "Add the …" prompt. An overdue What's next card gets a `--late` border (always with the Overdue word + icon too).

**Phone bottom bar (project page):** fixed, 3 equal buttons, 56 px tall: Add photo · **Mark done** (main) · Add note. On phone the What's next "Mark done" is hidden so there is one main button.

**Quick create:** a sheet (centered on laptop, bottom sheet on phone): "New project", Project name field, Photo: Take photo / Choose photo, the note "The location is read from the photo if it has one.", Cancel + **Create**. Create opens Home with the "Project created" toast. The new project starts in Planning.

**Toast:** bottom center, 2 px `--done` border, "✓ Project created" / "Marked done" / "Saved" + Undo button; disappears after 4 s.

## 5. Rules

- **Tap targets at least 48 × 48 px**, with space between them (measured: 0 under 48 on all 26 screens).
- **Status is always a word plus an icon, never color alone:**
  - Overdue → warning triangle, `--late`
  - Due soon → clock, `--soon`
  - This week → calendar, `--info`
  - On track → check in circle, `--done`
  - Done → check, `--done`
  - Synced → check in circle; Offline → warning triangle
- Icons are 22 px line icons with a 2.2 stroke (20 px inside status labels); see the `I` map in `shared/app.js`.
- Text never sits on photos. Every photo gets a solid `--strip` label.
- Plain words only. Use the brief's glossary (section 3.5), e.g. "Permit to drill", "Cleanup bond", "Land manager", "Early cleanup". If an agency form name must appear, plain words first, official name small after.

## 6. Screens and states (all in shots/)

| Screen | Laptop | Phone |
| --- | --- | --- |
| Home | laptop-home | phone-home |
| Project page | laptop-item | phone-item |
| Quick create | laptop-quickcreate | phone-quickcreate |
| Coming up (Overdue / This week / Later) | laptop-comingup | phone-comingup |
| Photos | laptop-photos | phone-photos |
| Settings (Sync, Storage on this device, About; no disclaimer) | laptop-settings | phone-settings |
| Home empty (first run: one big "Add your first project" tile, no dummy data) | laptop-home-empty | phone-home-empty |
| Home loading ("Loading your projects" + spinner + gray placeholder blocks) | laptop-home-loading | phone-home-loading |
| Home error ("Could not open your projects", nothing lost, Try again / Open settings; sync line says Offline) | laptop-home-error | phone-home-error |
| Home success ("Project created" toast + Undo) | laptop-home-success | phone-home-success |
| Project loading / error / success ("Marked done" + Undo) | laptop-item-loading/-error/-success | phone-item-loading/-error/-success |

File names: `roomy-tiles--paper--<screen>.png`.

## 7. Dates

The mockup uses placeholder words (Due date, Check date, Time until due). **The real build shows a friendly date plus how far away it is: "Due Mon, Dec 14 · in 3 weeks", or "2 days overdue".** Never a raw timestamp. Let the line wrap to two lines ("Approval needed by Dec 14") and test it on the narrowest tile and phone width.

## 8. Do not

- No disclaimer on any screen. No DEMO labels, no demo project, no invented permit, bond or environmental-review numbers.
- No agency shorthand (BLM, NEPA, APD, O&G, ROW...) on screen.
- No text on photos, no status by color alone, no light-gray text, no meaning carried by hairline borders.
- No second colored button on a screen (move extras into a More menu if a screen needs more than three buttons).
- No High Desert palette (not chosen), no dark mode yet, no Basin Board chips or setup wizard.
- No bond math, no map layers or drawing tools, no logins or team features.
- Don't change token hex values without re-running `shared/contrast.py` and the audit (`?audit=1`, `shared/render.py`).

## 9. Leave alone

Phase list and order, approvals and cleanup bonds as records, surface and minerals owned separately, land manager, people and equipment, monitoring. These are the real domain jobs carried over from the field model.
