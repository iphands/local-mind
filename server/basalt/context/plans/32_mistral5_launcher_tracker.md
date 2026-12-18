# Plan 32 — Mistral 5 Nano Preview launcher: `./run-m5` — Tracker

## Overview

- Status: 0% complete (0/4 tasks)
- Start date: 2026-12-18
- Plan: `context/plans/32_mistral5_launcher.md`
- Evidence: this tracker's Evidence table; gate output in `captures/` (gitignored). Gate run by the agent on this host
  (docker reachable), image `iphands/basalt-blackwell:cu1343-sm120` = `cu1343-sm120-e013a79` (v0.9.0)

## Resume Instructions

1. Read `CLAUDE.md`, `context/plans/RULES.md` (in full), then `32_mistral5_launcher.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2`; `/mnt/noir` mounted. The gate blocks write to
   `/tmp/opencode/`: run them with that path pointed at a scratch directory.
3. Ordering: T1 → T2 → T3 (the owner's boot) → T4. First thing on resume: `docker ps` — the owner boots without saying so.
4. Commit per task as `[basalt][P32][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `./run-m5`, gate checks, README | `run-m5`, `RULES.md`, `README.md` | pending | |
| 2 | T2: other launchers point at `./run-m5` | `run`, `run-hy4`, `run-ink`, `run-deepseek` | pending | |
| 3 | T3: the owner's boot | tracker | pending | owner |
| 4 | T4: harvest and close | `context/`, SERIES | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
