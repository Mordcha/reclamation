# TRACKER

Source: https://app.notion.com/p/3d99edbe45528140ad2ae7abbcb29a5f
Snapshot copy as of 2026-11-21 (America/Denver). Notion stays the live source.
Notion last edited (UTC): 2026-11-22T04:02:09.929Z

Updated <date start="2026-11-21" /> (Mountain Time). The living task list is under <b>Current tracker</b> at the bottom of this page. The v0.0 demo section is finished history.

Source (VM): <code>/workspace/reclamation/v0/TRACKER.md</code>

Filed: 2026-09-12

# Reclamation v0.0 tracker

Tonight goal: demo (landing + dummy project + creation pipeline).

| Step | Owner | Status |
| --- | --- | --- |
| A Research starter kit (BLM + UT/WY/CO) | Scout | DONE |
| B Tech + screen map | Forge | DONE (CustomTkinter 6 + JSON <code>data/projects.json</code>) |
| C UI look | Face | DONE (Basin Board → v0/[face-look.md](http://face-look.md); Forge painted from it) |
| D Build Windows demo | Forge | DONE |
| E Dummy project populated | Forge | DONE (<code>DEMO-UT-UINTA-PAD-01</code> O&G only) |
| F Chief verify / pack | Chief | DONE |

## D/E ship (Forge / SuperGrok, 2026-09-06)

<p>
Runnable: <code>.venv/bin/python app/main.py</code>  
</p>

Headless: <code>.venv/bin/python app/main.py --check</code> (imports + store load <b>OK</b>)

- Landing dashboard (cards: type, state, surface manager, status, next due, bond status, acres)
- Wizard: 7 category pages → review → creates project on dashboard
- Detail view of the dummy (split-estate rows, authorizations, stored bonds, logistics, monitoring stub)
- Footer disclaimer on every screen
- Seed mix: <code>field-office specified (dummy — not a real mix)</code> — no fake BLM standard mix
- Bond amounts stored with <code>amount_source=dummy</code> — no calculators
- All dummy IDs <code>DEMO-*</code> — no live NEPA IDs
- No SMCRA instruments/phases on the O&G dummy

### Gaps (not blocking D/E)

- Face asked for 2–3 dummy site photos under <code>v0/assets/</code>. v0 uses a labeled canvas matte (“DUMMY SITE MATTE — not a real pad”) instead of raster assets. No PIL in the venv. <b>SUPERSEDED (2026-11-21):</b> the real build has no dummy data, so these photos are no longer needed.
- No screenshot pack for Face REVIEW yet. <b>SUPERSEDED (2026-11-21):</b> this was a v0 CustomTkinter item. Face has signed off on look v1 and on the current Windows screens.
- Second dashboard card (3809 notice) <b>not</b> shipped — tonight scope is one O&G dummy only. <b>PARKED:</b> still waiting on an owner yes.
- Off-site backup remains stub/docs only. <b>PARKED:</b> still waiting on an owner yes.

## Log

- 2026-09-06 \~00:46 MDT Chief Step F DONE: headless <code>--check</code> OK; research kit on disk (\~51 KB); landing + wizard + dummy <code>DEMO-UT-UINTA-PAD-01</code> verified. Routine deleted.
- 2026-09-06 Forge Step D+E DONE: SuperGrok Build. CustomTkinter 6, JSON store, wizard, dummy <code>DEMO-UT-UINTA-PAD-01</code>. Meter: SuperGrok. <code>--check</code> OK. GUI smoke: dashboard / detail / 7 wizard pages / review / create.
- 2026-09-05 MDT Face Step C DONE: Basin Board LOOK at <code>v0/face-look.md</code>.
- 2026-09-05 MDT Forge started SuperGrok Windows v0: CustomTkinter; dummy DEMO-UT-UINTA-PAD-01 (O&G split estate); app/ + data/.
- 2026-09-05 MDT Chief released B–E: Face LOOK + Forge Windows v0 after Scout kit.
- 2026-09-05 \~23:49 MDT Scout Step A DONE: <code>/workspace/reclamation/research/starter-kit.md</code> (\~51 KB). Meter: SuperGrok. No app build.
- Kickoff: channel Reclamation seated Chief, Scout, Forge, Face. Scout first.

## Current tracker (2026-11-21, Mountain Time)

Updated from the shipped work in [Mordcha/reclamation](https://github.com/Mordcha/reclamation). Nothing is merged. The v0.0 demo above is finished and has been replaced by the redesign.

Roadmap from the Nov 21 desktop test: <mention url="https://app.notion.com/p/4209edbe45528164b5fcec65e16f9aab">2026-11-21 Claim · Reclamation — roadmap from Nov 21 test</mention>

### Shipped

<table fit-page-width="true" header-row="true">
<tr>
<td>
Item
</td>
<td>
Status
</td>
<td>
Notes
</td>
</tr>
<tr>
<td>
v0.0 demo (CustomTkinter, 2026-09-06)
</td>
<td>
DONE — superseded
</td>
<td>
Replaced by the redesign. Historical log kept above.
</td>
</tr>
<tr>
<td>
Redesign brief and architecture
</td>
<td>
DONE
</td>
<td>
Approved Nov 20–21.
</td>
</tr>
<tr>
<td>
Face look v1
</td>
<td>
DONE — locked
</td>
<td>
Roomy tiles, Paper palette. <mention url="https://app.notion.com/p/41f9edbe455281c59989de29b97ed122">Reclamation look v1 — Roomy tiles · Paper (locked 2026-11-21)</mention>
</td>
</tr>
<tr>
<td>
Custom-core spike
</td>
<td>
DONE — not merged
</td>
<td>
PR #1, throwaway. Closing it is the owner's call.
</td>
</tr>
<tr>
<td>
Windows phase 1, laptop-first
</td>
<td>
DONE — not merged
</td>
<td>
[Pull request #2](https://github.com/Mordcha/reclamation/pull/2), Face signed off, zip sent to the owner. Run log: <mention url="https://app.notion.com/p/4209edbe45528136a852e1e73cc9d681">2026-11-21 Claim · Reclamation — phase 1 Windows build (Face signed off)</mention>
</td>
</tr>
<tr>
<td>
Change a project's phase
</td>
<td>
DONE — not merged
</td>
<td>
[Pull request #3](https://github.com/Mordcha/reclamation/pull/3), commit 01fec2b, Face yes, zip sent to the owner. Run log: <mention url="https://app.notion.com/p/4209edbe455281198a70ec4ad464ad87">2026-11-21 Reclamation — change a project's phase (Claim)</mention>
</td>
</tr>
</table>

### Pending

<table fit-page-width="true" header-row="true">
<tr>
<td>
Item
</td>
<td>
Status
</td>
<td>
Notes
</td>
</tr>
<tr>
<td>
Owner tests the phase-change build
</td>
<td>
Pending
</td>
<td>
The owner will test on his own.
</td>
</tr>
<tr>
<td>
Owner decides whether to merge PR #2 and PR #3
</td>
<td>
Pending
</td>
<td>
Owner's call. Do not merge without a yes.
</td>
</tr>
<tr>
<td>
Close the throwaway spike PR #1
</td>
<td>
Pending
</td>
<td>
Owner's call.
</td>
</tr>
<tr>
<td>
NAS sync
</td>
<td>
Pending — needs owner decisions
</td>
<td>
The sync share (suggested /volume1/Reclamation-sync), turning WebDAV on, where the signing keys live, the Windows warning vs a paid certificate, and a releases folder.
</td>
</tr>
<tr>
<td>
Android app, including the photo/camera freeze fix
</td>
<td>
Pending
</td>
<td></td>
</tr>
<tr>
<td>
Updater
</td>
<td>
Pending
</td>
<td></td>
</tr>
<tr>
<td>
Map panning
</td>
<td>
Pending
</td>
<td></td>
</tr>
<tr>
<td>
Fix the close X wrapping under the long title on move-back sheets
</td>
<td>
Pending
</td>
<td>
Face follow-up, not blocking.
</td>
</tr>
<tr>
<td>
Toast overlaps What's next at 1280
</td>
<td>
Pending — needs owner yes
</td>
<td>
Locked CSS; Face asked for an owner yes before changing it.
</td>
</tr>
<tr>
<td>
PARA Projects row
</td>
<td>
DONE
</td>
<td>
Created on the owner's live yes: <mention url="https://app.notion.com/p/4209edbe45528136ad07c9da0f456976">Reclamation</mention>
</td>
</tr>
</table>

### Parked (needs an owner yes)

<table fit-page-width="true" header-row="true">
<tr>
<td>
Item
</td>
<td>
Status
</td>
<td>
Notes
</td>
</tr>
<tr>
<td>
Off-site backup
</td>
<td>
Parked
</td>
<td>
Listed in the v0 gaps; still waiting.
</td>
</tr>
<tr>
<td>
Second 3809 notice card
</td>
<td>
Parked
</td>
<td>
Listed in the v0 gaps; still waiting.
</td>
</tr>
<tr>
<td>
Real BLM APIs
</td>
<td>
Parked
</td>
<td></td>
</tr>
<tr>
<td>
Multi-user
</td>
<td>
Parked
</td>
<td></td>
</tr>
<tr>
<td>
Production GIS
</td>
<td>
Parked
</td>
<td></td>
</tr>
</table>

### v0 items superseded

- Dummy site photos and a v0 screenshot pack are no longer needed. The real build has no dummy data, and Face has signed off on the current screens.
- CustomTkinter build tasks from the v0 demo are finished and have been replaced by the laptop-first build from Face's sketch.
