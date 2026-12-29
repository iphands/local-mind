# Plan 39 — Repin Basalt to `main` at `d73479e` (v0.12.0 and 2 commits) — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
- Start date: 2026-12-28
- Plan: `context/plans/39_basalt_repin_v0120.md`
- Evidence: the table below; logs in `captures/` (gitignored). Test environment: host `cosmo`, RTX PRO 6000 (GPU 0).

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `39_basalt_repin_v0120.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2`; the gate's `/tmp/opencode` pointed at a directory that exists.
3. Ordering: T1 → T2 → T3. T1 waits for the image: `docker images iphands/basalt-blackwell`, `ls captures | grep d73479e`.
4. Commit per task as `[basalt][P39][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.
5. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin, re-fit both patches, owner build, gate on the new image | `versions.env`, `patches/`, `Dockerfile`, `README.md` | in-progress | The agent's half is done; the owner is building |
| 2 | T2: owner boot on the new image | tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-28 | Both patches as Plan 37 left them on an export of `d73479e`, `patch -p1 --fuzz=0 --dry-run` | 3 hunks of `0001` and 2 of `0003` fail | 1 | the plan's Pre-Identified Issue |
| 2026-12-28 | The re-fitted patches: applied to a clean export with `--fuzz=0`; `PREFLIGHT_ONLY=1 ./build`; `GPU=none scripts/loader-test` | apply with no offset; `== patch fits` for both, `Check complete, no warnings found.`, `preflight ok`; `loader_test: ok`, `== exit:   0` | 1 | hashes `f818de048e41` (`0001`), `7a1b05eb69c3` (`0003`); host cases only |

## Notes / Deviations

- None yet.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `scripts/loader-test`'s card cases | not run on the card since Plan 29's image | the owner's run with the GPU free |
| `docs/` in the image | the web console's docs search reads `/opt/basalt/docs`, which our image has never shipped | an own plan, if the owner wants it |
