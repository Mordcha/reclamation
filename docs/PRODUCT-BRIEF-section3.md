## 3. Redesign brief

### 3.1 Principles

1. **Plain words only.** No agency shorthand anywhere on screen (glossary in 3.5). Write like a note to a smart friend.
2. **One clear thing to do per screen.** One main button, colored. Everything else is quiet. If a screen needs more than three buttons, move the rest into a "More" menu.
3. **Home = big tiles; left sidebar like Notion** that folds to icons on a laptop and becomes a slide-out menu on the phone. ([Notion sidebar help](https://www.notion.com/help/sidebar))
4. **Phase-aware.** Each project tile and page shows what matters *for the stage it's in* (table in 3.2).
5. **Photos tell the story.** Every project has a hero photo, a dated photo timeline, and a before/after slider. Watching a site recover should feel rewarding.
6. **Simple map** on the project page: one pin (from the first photo's location, or tapped in by hand), with a "Directions" link. No layers, no drawing tools.
7. **Quick create, fill in later.** Name + photo makes a project. The page then shows gentle "Add the permit date" prompts instead of a 7-page form.
8. **Updates in three taps or fewer** from the phone: Add photo · Mark done · Add note, always at the bottom.
9. **Sun-proof.** Contrast and size targets in 3.7. Status always uses a word and an icon, never color alone.
10. **Real data only.** No demo project, no "DEMO" labels. First run is an empty, friendly "Add your first project" screen.
11. **No disclaimer on screens.** Removed per your Nov 12 decision.

### 3.2 What to show at a glance, by phase

Phase names are rewritten in plain words (the original kit's names in brackets).

| Phase | Tile shows (home) | Top of project page shows |
| --- | --- | --- |
| Planning (planning/baseline) | Studies done (e.g. 3 of 5), next study due | Checklist of studies, target start date, hero photo of the untouched site ("before") |
| Getting approvals (authorization) | Approvals still waiting, "Approval needed by" date | Each approval: who issues it, status, date needed; whether the cleanup bond (cleanup guarantee) is posted |
| Building (construction/disturbance) | Acres disturbed vs. planned | Topsoil saved and where, last inspection date, latest site photo |
| Running (operations) | Next inspection date | Acres in use vs. already reseeded |
| Early cleanup (interim reclamation) | Acres reseeded, next weed/erosion check | Before/after slider, upcoming checks |
| Closing earthwork (abandonment/earthwork) | % regrading done | Equipment removal checklist, as-built photos |
| Final reseeding (final reclamation/revegetation) | Seeding window dates | Seed applied, mulch/erosion work, photo log |
| Watching regrowth (monitoring/liability period) | Seasons done (e.g. 2 of 5), next visit | Plant-cover trend, before/after photo pair, next monitoring visit |
| Bond release (bond release/closeout) | Release requested? date of agency visit | Amount still held, inspection date, what's left |

**Every tile, every phase:** hero photo, project name, phase name + progress bar, the single most urgent item with a plain date ("Due Mon, Dec 14, in 3 weeks"), and a flag if something is overdue.

**Home "Needs you" strip** above the tiles: up to 5 items across all projects, sorted overdue first, then this week. Tap one to jump straight to it.

### 3.3 Screens

1. **Home**: "Needs you" strip, then one big photo tile per project (2–3 across on a laptop, 1 across on a phone), then a "+ New project" tile.
2. **Sidebar** (folds away): Home · Projects (each by name with a tiny photo) · Coming up · Photos · Settings. Search at the top. Sync status line at the bottom.
3. **Project page**: hero photo + name + phase strip → "What's next" card (phase-aware) → Photo timeline → Map → Details in folded sections (Approvals, Bond, People & equipment, Notes). Bottom bar on phone: Add photo · Mark done · Add note.
4. **Quick create**: a sheet with Name + Take/choose photo → Create. Location is read from the photo if it has one.
5. **Photo timeline**: photos by date, grouped by phase; before/after slider; add a caption in one tap.
6. **Coming up**: everything due across projects: Overdue · This week · Later.
7. **Settings**: sync status and folder, storage used, about. (No disclaimer.)
8. **First run / empty state**: one big "Add your first project" tile, no dummy data.

### 3.4 Quick create flow

Tap **+ New project** → type a name → take or pick a photo → **Create** (3 steps). The project opens with phase "Planning" and a short "Fill in when you're ready" list: location, land manager, approvals, bond, key dates. Each is one tap to open.

### 3.5 Plain-language glossary (replaces shorthand on every screen)

| Shorthand in v1 / research | Show this instead |
| --- | --- |
| BLM | Bureau of Land Management (or "federal land office") |
| NEPA review | Environmental review |
| APD | Permit to drill |
| SUPO | Surface use plan |
| COAs / stipulations | Permit conditions |
| O&G | Oil and gas |
| ROW | Right-of-way (access permit) |
| 3809 notice / plan | Hardrock mining notice / plan |
| SMCRA | Federal coal mining law |
| Authorization | Approval / permit |
| Interim reclamation | Early cleanup |
| Final reclamation | Final cleanup |
| Monitoring / liability period | Watching regrowth |
| Bond / financial guarantee | Cleanup bond (money held to guarantee cleanup) |
| Obligee | Who holds the bond |
| Split estate | Surface and minerals owned separately |
| Surface management agency | Land manager |
| Disturbed acres | Acres disturbed |
| PMLU | Planned land use after cleanup |
| PLS rate | Live seed rate |
| BMPs | Erosion controls |
| TES | Protected plants and animals |
| NHPA §106 | Historic and cultural review |
| FAN | Final cleanup notice |
| RCE | Cleanup cost estimate |

Rule: if an agency form name has to appear (for example on an approval record), show the plain words first and the official name in small text after it.

### 3.6 Two palette directions for the mockups

Starting points for Face only. **Face chooses the final colors.** Values are listed so both directions start sun-safe.

| Role | A · "Paper" (Notion-white) | B · "High Desert" (earthy, grown from Basin Board) |
| --- | --- | --- |
| Page | white `#FFFFFF` | warm paper `#F4F1EA` |
| Cards / sidebar | soft gray `#F7F7F5` | `#FAF8F4` |
| Main text | near-black `#191919` (17.6:1) | `#1C1914` (15.5:1) |
| Secondary text | `#4B4A47` (8.9:1) | darker than Basin Board's muted: `#574F45` (7.1:1) |
| One accent (main button) | deep blue, e.g. `#155E9C` (white text 6.8:1) | deep sage, e.g. `#2F5A41` (white text 7.9:1) |
| "Due soon" | amber text, e.g. `#8A5A00` (5.9:1) + clock icon | `#7A5200` (6.5:1) + clock icon |
| "Overdue" | red text, e.g. `#A3341F` (6.8:1) + alert icon | `#9E3B2C` (6.4:1) + alert icon |
| Feel | Calm, clean, photos carry all the color | Outdoors, warm, ties to the land |

**Finding from the contrast check:** Basin Board's current "due soon" gold `#C4A35A` is only **2.3:1** on its card color, and "overdue" red `#B85C4C` is **4.2:1**. Both fail in sunlight and need darker versions in either direction.

A possible third direction for Face: **Paper canvas + earthy accents** (white page, sage button, warm photo frames).

### 3.7 Sun-readable type and contrast targets

- Main text contrast **at least 7:1** (the strictest level, AAA, in WCAG 2.2, the Web Content Accessibility Guidelines). All other text at least 4.5:1. Icons, borders and input outlines at least 3:1. [WCAG 2.2](https://www.w3.org/TR/WCAG22/)
- Phone: body text 17–18 px, labels never under 15 px, key numbers (dates, %) 28 px or larger. Laptop: body 16 px, tile titles 20–22 px.
- Text weight medium (500) or heavier for anything small; no thin or light fonts.
- Tap targets at least 48 × 48 (Android's guideline), with space between them.
- Status = word + icon + color (never color alone). No light-gray text on white. No meaning carried by hairline borders.
- Photos get a solid label strip, not text laid over the image.
- Check every mockup in a "sun test": screen brightness at 100%, outdoors, or a washed-out simulation.

### 3.8 Fixes carried into this round (already decided Nov 12)

- **Remove the disclaimer from every screen**, and remove the automated test (npm test) that fails the build if the disclaimer is missing. Nothing replaces it unless you ask.
- **Date bug:** the dashboard's next-due date shows a raw computer timestamp. Fix: always show a friendly date plus how far away it is: "Mon, Dec 14 · in 3 weeks" (or "2 days overdue").
- **Cut-off text:** the "Authorization needed by" line is clipped on the card. Fix: reword to "Approval needed by Dec 14", allow it to wrap to two lines, and test on the narrowest tile and phone width.
- **Remove the demo project and all "DEMO" labels** (your answer 22). The rule "never invent live permit, NEPA or bond numbers" stays.

