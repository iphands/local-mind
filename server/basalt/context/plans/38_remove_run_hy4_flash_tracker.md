# Plan 38 — Remove `./run-hy4-flash`; let the gate check launchers whose pack is not on disk — Tracker

## Overview

- Status: 0% complete (0/2 tasks)
- Start date: 2026-12-23
- Plan: `context/plans/38_remove_run_hy4_flash.md`
- Evidence: the table below; gate output in `captures/` (gitignored)

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `38_remove_run_hy4_flash.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2`.
3. Ordering: T1 → T2.
4. Commit per task as `[basalt][P38][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: remove the launcher; stand-in packs in the gate | `run-hy4-flash`, `preload`, `run-*`, `scripts/stand-in-packs`, `RULES.md`, `README.md`, `AGENTS.md` | pending | |
| 2 | T2: harvest and close | `context/`, `SERIES.md`, Plans 11, 12, 17 | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
