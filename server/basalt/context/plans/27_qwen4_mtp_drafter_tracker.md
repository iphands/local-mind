# Plan 27 — Qwen4-35B-A3B drafts with its MTP layer by default: `DRAFTER=mtp` in `./run-qwen4` — Tracker

## Overview

- Status: 67% complete (2/3 tasks)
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
| 2 | T2: owner boot with the MTP drafter | tracker Evidence | done | The owner's `./run-qwen4` on `1e7dd216ad92` (engine `v0.7.1`), start of 2026-12-10 11:31 PST: the command has `--drafter mtp`, the start line says `drafter=mtp`, the engine log has `mtp: draft layer loaded` and no line naming DFlash 2; 1,200 of 1,205 requests `end=stop`, the other five are the client's (3 cancelled, 2 prompts longer than the context) (Evidence row 5). Rates recorded, not judged: the boot ran `--kv fp16` (the owner's), Plan 24 T2's DFlash 2 session `--kv int8`, and the request mixes differ. |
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
| 2026-12-12 | T2, read-only at 16:20 PST from the owner's running container (the reads of Plan 26 tracker, Evidence row 6): `docker inspect basalt`, `docker logs basalt`, this start's part of `storage/cache/basalt/2b6e2668d86e1b56/engine.log` (9,383 lines from `12-10 19:31:39`), `grep -ci dflash` on it | Command: `… --reasoning-budget-tokens 262144 --drafter mtp --temperature 1.0 … --repetition-penalty 1.0 --drafter mtp` (the preset's, then one more from the caller's `EXTRA_ARGS`); server line `cosmo-6000  ctx=400000 kv=fp16 ple-io=ram drafter=mtp max-running=6 spec=8 …`. Engine log: `mtp: draft layer loaded, 1116 MiB of VRAM (experts 216, dense 0)`, `mtp: draft head over 106568 tokens`; `dflash` lines: 0. 1,205 `done` lines: 1,200 `end=stop`, 3 `end=cancelled`, 2 `end=error` (prompts of 408,078 and 409,967 tokens against a 400,000 context). Replies of 200 tokens or more (1,025): decode 84.0 / 520.9 / 967.1 tok/s (min / median / max); drafts accepted 40 / 69 / 100 % | 1 | one session, six slots often busy at once (`total 912t/s` with four decoding): no A/B. The three earlier starts on this image (2026-12-08 UTC) loaded a 737 MiB draft layer, this one 1,116 MiB: the difference was not looked into |

## Notes / Deviations

- The plan file and T1 land in one commit: the plan was written while the owner's v0.7.1 build ran, and T1 was
  verified on that image as soon as it existed (Plan 25 T1 did the same).

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| A/B the two drafters on this card | Plan 26's follow-up still stands: the card's MTP and DFlash 2 numbers are from separate runs on an RTX 5090 | Plan 05, or a plan of its own if wanted |
