# Plan 34 — Rename the launchers to the models' full names — Tracker

## Overview

- Status: 0% complete (0/2 tasks)
- Start date: 2026-12-19
- Plan: `context/plans/34_launcher_full_names.md`
- Evidence: this tracker; the before/after captures and gate output in the agent's scratch and `captures/` (gitignored)

## Resume Instructions

1. Read `CLAUDE.md`, `context/plans/RULES.md` (in full), then `34_launcher_full_names.md`.
2. Environment: docker as yourself; `shellcheck`; `python3`; `/mnt/noir` mounted; the gate's `/tmp/opencode` pointed at a scratch directory.
3. Ordering: T1 → T2. T1 is one commit: the gate cannot pass half-renamed.
4. Commit per task as `[basalt][P34][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: rename, rewrite the live references, gate | launchers, `RULES.md`, README, agent files | pending | |
| 2 | T2: harvest and close | `context/`, SERIES | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-19 | Before any edit, at `7830dc7`: `DRY_RUN=1` of `./run`, `./run --single`, `./run-qwen4`, `./run-qwen4 --single`, `./run-hy4`, `./run-ink`, `./run-deepseek`, `./run-m5`, `./run-m5 --single`, `./run-muse`, `./run-muse --single`; `--help` of the six; the six non-wrapper launchers on four real packs (Muse, Mistral, DeepSeek, Inkling) | 41 captures; every default dry run rc 0 | 1 | the T1 diff's baseline |

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
