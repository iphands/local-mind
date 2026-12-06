# Plan 24 — Repin Basalt to v0.7.0 (`bf55f01`) for the new Qwen4 pack, and retire `patches/0002` — Tracker

## Overview

- Status: 0% complete (0/4 tasks)
- Start date: —
- Plan: `context/plans/24_basalt_repin_v070.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Test environment: host `cosmo`,
  RTX PRO 6000 (GPU 0), packs on NFS.

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `24_basalt_repin_v070.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2` (gate step 2c); `/mnt/noir`
   mounted; the gate's scratch paths pointed at a directory that exists.
3. Ordering: T1 → T2 → T3 → T4. **T1's `versions.env` edit and the patch removal stay uncommitted until
   the owner's `./build` has made the image**: gate steps 5, 5b and 6 need one, and step 2c's new form
   fails on the old pin.
4. Commit per task as `[basalt][P24][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.
5. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to `bf55f01`, retire `0002`, rework gate step 2c, owner build, gate on the new image | `versions.env`, `patches/`, `RULES.md`, `README.md` | pending | |
| 2 | T2: owner boot, `./run-qwen4` on the new pack | tracker Evidence | pending | |
| 3 | T3: close Plan 23 as superseded | `23_*` → `abandoned/`, `SERIES.md` | pending | |
| 4 | T4: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|

## Notes / Deviations

- The plan was written after T1's agent half had run and while the owner's build ran (owner: "Hurry and I
  will run the build"). Its Key Facts are that half's output; nothing was committed before this plan.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
