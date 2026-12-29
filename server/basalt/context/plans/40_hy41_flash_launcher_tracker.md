# Plan 40 — Hy4.1-flash launcher: `./run-hy4.1-flash` — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
- Start date: 2026-12-28
- Plan: `context/plans/40_hy41_flash_launcher.md`
- Evidence: the table below; logs in `captures/` (gitignored). Test environment: host `cosmo`, RTX PRO 6000 (GPU 0).

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `40_hy41_flash_launcher.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2`; the gate's `/tmp/opencode` pointed at a directory that exists.
3. Ordering: Plan 39 T1 first (the image), then T1 → T2 → T3. T1 also needs the whole pack on disk.
4. Commit per task as `[basalt][P40][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.
5. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: the launcher, the pointers, the gate | `run-hy4.1-flash`, `run-*`, `RULES.md`, `README.md`, `AGENTS.md` | in-progress | Written; waits for the image and the download |
| 2 | T2: owner boot | tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-28 | Gate 1, 2, 2b, 2c and 4 with the launcher in the tree, the download at about 20% and no image yet | `PRODUCT_B=13`, `shellcheck ok` ×2, `parser ok`; step 4 fails only for the launcher's default pack, which it refuses as incomplete | 1 | stand-in packs pass every other check of it |

## Notes / Deviations

- None yet.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `context/pitfalls.md` still says Hy4-flash refuses `--ple-io ram` | true at `ad274aa`; the engine has taken it since v0.6.0 | T3 |
