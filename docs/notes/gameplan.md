# GAMEPLAN

Source: https://app.notion.com/p/3d99edbe455281d0a801f45f67091273
Snapshot copy as of 2026-11-21 (America/Denver). Notion stays the live source.
Notion last edited (UTC): 2026-09-12T23:01:59.970Z

Source (VM): <code>/workspace/reclamation/v0/GAMEPLAN.md</code>

Filed: 2026-09-12

# Reclamation — v0.0 game plan (tonight)

## Product

Windows desktop app for <b>land reclamation project management</b>.

Single-user project manager. Local storage + secure off-site backup later.

Heavy visual / presentation-ready. Menu-style project setup by category → consolidated plan → project dashboard.

## Tonight done-definition (v0.0 demo)

1. Landing dashboard of projects + status (dummy data OK)
2. One dummy project fully populated (status, due dates, logistics, timeline, equipment, staff)
3. Project-creation pipeline (category pages → review → creates project on dashboard)
4. Starter research kit on disk (Scout) before build polish

## Order

| Step | Owner | Gate |
| --- | --- | --- |
| A Research starter kit | Scout | <b>FIRST</b> — Forge/Face hold until A DONE |
| B Tech + screen map | Chief (brief) + Forge | After A |
| C UI look lock (presentation aesthetic) | Face REVIEW/LOOK | After A; before Forge paints |
| D Build Windows v0 demo | Forge (Grok Build / SuperGrok) | After A (+ Face direction) |
| E Dummy project + sample images | Forge (+ Face assets notes) | With D |
| F Smoke walkthrough + pack | Chief verify | After D |

## Stack assumption (Chief default — Forge may refine after research)

- Windows-first desktop: Python + customtkinter or similar (fast demo), or Electron if Build prefers — pick one and stick.
- Local SQLite or JSON store under <code>/workspace/reclamation/</code>.
- No cloud accounts tonight. Off-site backup = stub/docs only for v0.

## Parked tonight

Real BLM API integrations, multi-user auth, production GIS, real off-site backup service, new bots.

## Paths

- Hub: <code>/workspace/reclamation/</code>
- Research: <code>/workspace/reclamation/research/starter-kit.md</code>
- Tracker: <code>/workspace/reclamation/v0/TRACKER.md</code>
