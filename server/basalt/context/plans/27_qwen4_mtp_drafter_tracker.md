# Plan 27 — Qwen4-35B-A3B drafts with its MTP layer by default: `DRAFTER=mtp` in `./run-qwen4` — Tracker

## Overview

- Status: 33% complete (1/3 tasks)
- Start date: 2026-12-07
- Plan: `context/plans/27_qwen4_mtp_drafter.md`
- Evidence: the table below. Test environment: host `cosmo`, RTX PRO 6000 (GPU 0), the Qwen4 pack on NFS.

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `27_qwen4_mtp_drafter.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2`; `/mnt/noir` mounted.
3. Ordering: T1 → T2 → T3. T2 is the owner's boot; read the running container, send it nothing.
4. Commit per task as `[basalt][P27][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**.
   Never push.
5. Rule P1: other writers are live here (Plans 25 and 26). Stage explicit paths; re-read `SERIES.md` before
   editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `DRAFTER` in `./run-qwen4`, gate step 4, README | `run-qwen4`, `RULES.md`, `README.md` | done | `DRAFTER=${DRAFTER:-mtp}`, refused unless `mtp`/`dflash2` (`## DRAFTER must be mtp or dflash2, got 'x'.`, exit 1); the preset passes `--drafter $DRAFTER` after `--reasoning-budget-tokens`; `EXTRA_ARGS` still comes last. Step 4: `need qwen4` expects `--drafter mtp`; new `DRAFTER=dflash2` and `DRAFTER=x` checks; the control (HEAD's launcher under the new step) fires four ways (Evidence rows 1–3). Step 5b by hand on both engines' parsers for the real pack (row 2), then the full gate on the v0.7.1 image (row 4). Committed with the plan's own files. |
| 2 | T2: owner boot with the MTP drafter | tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-07 | T1: `shellcheck -x run-qwen4`; with `IMAGE_OVERRIDE=…:cu1343-sm120-bf55f01`, `DRY_RUN=1 ./run-qwen4` (default, `DRAFTER=dflash2`, `--single`, `DRAFTER=x`, `EXTRA_ARGS='--drafter dflash2'`) | lint: no output. Default words: `… --max-running 6 --vision dynamic --reasoning-effort xhigh --reasoning-budget-tokens 262144 --drafter mtp --temperature 1.0 …`; `DRAFTER=dflash2` → `--drafter dflash2`; `--single` → `--max-running 1`, `--drafter mtp`; `DRAFTER=x` → `## DRAFTER must be mtp or dflash2, got 'x'.`, exit 1; `EXTRA_ARGS` → `--drafter mtp` then `--drafter dflash2` | 1 | before the change: 0 `--drafter` words (the plan's Pre-Identified command) |
| 2026-12-07 | T1: gate step 5b's snippet by hand on image `cu1343-sm120-bf55f01` (v0.7.0) for the real pack, four words sets | `pack flags ok (run-qwen4 default: qwen4exp takes --max-context 400000 --kv int8 --ple-io ram --drafter mtp --max-running 6)`; `… DRAFTER=dflash2: … --drafter dflash2 …`; `… EXTRA_ARGS=--drafter dflash2: … --drafter mtp --drafter dflash2 …` (the engine's parser assigns, so the last wins: `src/models/qwen4exp/flags.cpp:82-84`); `EXTRA_ARGS=--drafter bogus` → `FAIL(pack-flags) …: --drafter: mtp or dflash2` | 1 | the model's own parser, no GPU |
| 2026-12-07 | T1: gate step 4 alone, then its control: the same step with `HEAD`'s `run-qwen4` (`git show HEAD:server/basalt/run-qwen4`) put back for the run | new launcher: `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, no `FAIL`. Control: `FAIL(dry:qwen4) missing: --reasoning-budget-tokens 262144 --drafter mtp`, `FAIL(dry:qwen4-drafter) DRAFTER=dflash2 is not passed`, `FAIL(dry:qwen4-drafter) took DRAFTER=x`, `FAIL(dry:qwen4-drafter) the refusal does not name the knob` | 1 | fires; the new launcher was restored after |
| 2026-12-07 | T1: project gate 1–6 with 5b on image `1e7dd216ad92` (v0.7.1, Plan 26 T1), on this commit's tree | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=9 AUDIT_B=5 TOTAL_B=14`; `env ok`; both `shellcheck ok`; `parser ok (HEAD, 2 patches: …)`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (4 engine, 15 server: 144 engine flags known)`; five `pack flags ok`, `./run-qwen4`'s `qwen4exp takes --max-context 400000 --kv int8 --ple-io ram --drafter mtp --max-running 6`; `imports ok (58 serve modules)`; no `FAIL`; exit 0 | 1 | `4 engine`: `--drafter` is the fourth engine flag the launchers pass |

## Notes / Deviations

- The plan file and T1 land in one commit: the plan was written while the owner's v0.7.1 build ran, and T1 was
  verified on that image as soon as it existed (Plan 25 T1 did the same).

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| A/B the two drafters on this card | Plan 26's follow-up still stands: the card's MTP and DFlash 2 numbers are from separate runs on an RTX 5090 | Plan 05, or a plan of its own if wanted |
