# Plan 35 — `./run-two`: Muse Glimmer 1.5 on :8700 and Qwen4-35B-A3B on :8710, one card — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
- Start date: 2026-12-19
- Plan: `context/plans/35_run_two.md`
- Evidence: this tracker; gate output in `captures/` (gitignored)

## Resume Instructions

1. Read `CLAUDE.md`, `context/plans/RULES.md` (in full), then `35_run_two.md`.
2. Environment: docker as yourself; `shellcheck`; `python3`; `/mnt/noir` mounted; the gate's `/tmp/opencode` pointed at a scratch directory.
3. Ordering: T1 → T2 (owner: `docker stop basalt`, then `./run-two`) → T3. First thing on resume: `docker ps`.
4. Commit per task as `[basalt][P35][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `./run-two`, gate, README | `run-two`, `RULES.md`, `README.md` | pending | |
| 2 | T2: the owner's boot | tracker | pending | |
| 3 | T3: the rule, harvest, close | `AGENTS.md`, `context/`, SERIES | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-19 | Read: `lib/common.sh` (`refuse_busy`), the two launchers' knobs, `vendor/basalt/docs/running.md` (`--kv-pool`, elastic KV), `data/flags.toml` (`kv-pool`, `vram-reserve-mib`, `expert-cache`), the Qwen4 engine log of 2026-12-17 05:58 (`storage/cache/basalt/2b6e2668d86e1b56/engine.log`), Plan 33 T3's Muse start | `refuse_busy` checks only the given port and names; `--kv-pool full` holds `max-running × max-context` from start with flat VRAM; Qwen4 at 400,000 × 6: `expert cache 10240 slots, 16.88 GiB`, `the other 26.61 GiB of KV`, `dense_i8: 1355 MiB`, MTP `737 MiB`, reserve 544 MiB; Muse: weights 16.33 GiB, KV 6.9 KiB a position | 1 | the plan's fit estimate, about 81 GiB |

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
