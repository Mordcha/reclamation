# Face look

Source: https://app.notion.com/p/3d99edbe455281e2a8dbe6cf79e847c8
Snapshot copy as of 2026-11-21 (America/Denver). Notion stays the live source.
Notion last edited (UTC): 2026-09-12T23:01:59.970Z

Source (VM): <code>/workspace/reclamation/v0/face-look.md</code>

Filed: 2026-09-12

# Reclamation v0 — Face LOOK PROPOSAL (2026-09-05)

Chief asked. Scout kit read: <code>/workspace/reclamation/research/starter-kit.md</code>.

Owner quiet. Forge implements. No Figma required for v0 (CustomTkinter / ttk ok).

## (1) Direction name

<b>Basin Board</b> (recommended) — light presentation desk for Intermountain West reclamation PMs. Image-forward project cards, calm earth palette, one accent. Not neon. Not cave-dark. Not generic construction PM chrome.

## (2) Layout

### A. Landing dashboard (all projects)

- Top bar: app name <b>Reclamation</b> · New project (accent) · Search · Filter by type (O&G / locatable / coal / ROW).
- Main: <b>card grid</b> (2–3 columns). Each card = one project, image-forward:
  - Top: wide site photo strip (dummy landscape / pad photo; placeholder OK).
  - Over photo: type chip + status chip.
  - Body: project name, state, surface manager, <b>next due date</b>, bond status, disturbed acres.
  - Thin <b>phase ribbon</b> under the photo (8 phase ticks from Scout kit: Planning → … → Bond release). Current phase filled; past muted; future pale.
- Empty state: one large “New project” card.
- Footer disclaimer (Scout): not legal advice / demo data.

### B. Project open (entire project at a glance)

- Header: photo banner + name + type + status + Edit.
- Below: <b>six panels in one scroll</b> (no nested card stacks):
  1. Status & next due (big date)
  2. Timeline (horizontal phase track + key due dates)
  3. Authorizations (table: type · issuer · ID · status · expires) — multi-row
  4. Bonds (table: obligee · type · amount stored · covers · status) — amounts as stored text, no calculator
  5. Logistics (equipment list + staff/contacts by <b>role</b>)
  6. Reclamation & monitoring stub (seed mix note, next monitoring season)
- Always show split-estate fields: surface owner · mineral owner · surface-management agency · state regulator as separate labeled rows.
- Right rail optional: “Next actions” list (3–5 due items). Keep rail narrow so the six panels stay readable on one laptop screen.

### C. Setup wizard (menu-style)

- Left: vertical category menu (Scout order):
  1. Identity & type
  2. Location & jurisdiction
  3. Authorizations
  4. Bonds
  5. Timeline & due dates
  6. Logistics / equipment / contacts
  7. Reclamation & monitoring
- Right: form for the selected category (one page at a time).
- Bottom bar: Back · Next · Review (appears after all categories touched).
- <b>Review page</b>: consolidated read-only summary of every category → <b>Create project</b> (accent). Cancel returns to landing without saving.
- Dummy IDs must look fake: <code>DEMO-NEPA-001</code>, <code>DEMO-UT-UINTA-PAD-01</code> — never plausible live NEPA/bond IDs.

## (3) Type

- UI: Inter / Segoe UI / system sans. 14–16 body, 12 muted labels, 20–24 project titles.
- Cards: short lines; no jargon walls. Phase names from Scout kit (plain words).
- Tables: readable at desk distance; zebra optional via panel tint, not gray-on-gray.

## (4) Palette (roles + hex)

Light desk first.

| Role | Hex | Use |
| --- | --- | --- |
| bg | <code>#F4F1EA</code> | Window / page |
| panel | <code>#FAF8F4</code> | Cards, form panes |
| line | <code>#C9C0B0</code> | Borders, dividers |
| text | <code>#1C1914</code> | Primary ink |
| muted | <code>#6B6458</code> | Labels, secondary |
| accent | <code>#3D6B4F</code> | Primary actions only (New / Create / Open) |
| accent-hover | <code>#4A7F5E</code> | Hover |
| danger | <code>#B85C4C</code> | Overdue / errors only |
| warn | <code>#C4A35A</code> | Due soon chip (status only) |
| photo-matte | <code>#2A322C</code> | Under site photos if letterboxing |

One accent on a screen. Status chips use muted / warn / danger — not a second brand color.

## (5) Controls

- Primary: filled accent (New project, Create project, Open).
- Secondary: outline / muted (Back, Cancel, Export later).
- Chips: type (O&G, Locatable, Coal, ROW) + status (On track / Due soon / Overdue / Interim / Monitoring).
- Wizard menu item: selected = accent left bar + panel fill; unselected = muted text.
- Tab order: search → filters → cards; wizard: menu → fields → Next.
- Enter: Create on Review; Open on focused card.

## (6) Option B

<b>Strip Board</b> — same palette and fields, but landing is a dense table (Scout dashboard columns) with a thin photo thumbnail column instead of large cards. Faster for 20+ projects; less presentation punch. Prefer Basin Board for tonight’s demo; keep Strip Board as the scale-up layout.

## (7) Forge build notes

- Stack: CustomTkinter or ttk on Windows — pick one. Light theme only for v0.
- Image-forward: each card needs a photo path; ship 2–3 dummy site images under <code>/workspace/reclamation/v0/assets/</code>.
- One populated dummy: <code>DEMO-UT-UINTA-PAD-01</code> per Scout kit §8 (Uinta, private surface / federal minerals, APD+SUPO+state O&G, bonds as records, interim reclamation, seed mix labeled dummy).
- Do <b>not</b> compute bond dollars or mint fake live NEPA IDs.
- Footer disclaimer on every screen.
- After paint: screenshot landing + project open + wizard Review for Face REVIEW (Ship/Fix).

## (8) Leave-alone

- Scout field model (phases, instruments, bonds as records, split estate).
- No cloud, no multi-user, no real GIS, no bond calculator.
- Ratings / Reader’s Mark / Crossbox branding — different product; do not reuse Forest Desk greens as the only look (this palette is warm paper + sage accent).
