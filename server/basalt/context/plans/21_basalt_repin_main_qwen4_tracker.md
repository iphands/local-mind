# Plan 21 — Repin Basalt to `main` at `fb5945a` (Qwen4-35B-A3B) and rebuild the image — Tracker

## Overview

- Status: 60% complete (3/5 tasks)
- Start date: 2026-12-04
- Plan: `context/plans/21_basalt_repin_main_qwen4.md`
- Evidence: the table below; build logs in `captures/` (gitignored). Test environment: host `cosmo`,
  RTX PRO 6000 (GPU 0), packs on NFS.

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `21_basalt_repin_main_qwen4.md`.
2. Environment: docker as yourself; `shellcheck` 0.11.0; `/mnt/noir` mounted; the gate's scratch
   paths pointed at a directory that exists.
3. Ordering: T1 → T2 → T5 → T3 → T4. **T2's `versions.env` edit stays uncommitted until the owner's
   `./build` has made the image**: gate steps 5, 5b and 6 need one.
4. Commit per task as `[basalt][P21][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: the slot flag follows the image | `lib/common.sh`, `run`, `run-hy4`, `run-ink`, `RULES.md`, `README.md` | done | `slots_flag` in `lib/common.sh` answers `--parallel` for the seven commits built up to v0.6.2 (by `ai.basalt.ref` label), `--max-running` for anything else; the three launchers pass it. `./run` and `./run-hy4` say `N slots × up to M (one KV pool)` with the new flag. Gate step 4 expects the image's flag and checks both by literal. Gate 1–6 with 5b pass on the v0.6.2 image (Evidence row 2). The new flag itself is proven at T2, on an image that has it. |
| 2 | T2: repin to `fb5945a`, preflight, owner build, gate on the new image | `versions.env`, `README.md` | done | The owner's `./build` (2026-12-04) made image `f3d3aebd124e` = `cu1343-sm120-fb5945a`, labels `ai.basalt.ref=fb5945a3…` and `ai.basalt.patches=0001-buffered-io-switch.patch:9749aedd8f99`. The patch applied with no fuzz. Gate 1–6 with 5b pass on it; step 5's control fires (Evidence row 3). **Not a boot**: that is T3. |
| 3 | T3: owner boots, the Qwen4 pack first | tracker Evidence | blocked | **The Qwen4 boot is recorded (2026-12-04): `./run-qwen4` serves, 9 of 9 requests `end=stop` (Evidence row 4).** `./run`, `./run-hy4` and `./run-ink` wait on the owner's next use of each. |
| 5 | T5: `./run-qwen4`, a coding preset over `./run` | `run-qwen4`, `RULES.md`, `README.md` | done | Context 400000, effort `high`, thinking cap 262144, Qwen's thinking-mode sampling. The cards name no coding-only settings. Gate 1–6 with 5b pass: `pack flags ok (./run-qwen4: qwen4exp takes --max-context 400000 --kv int8 --ple-io ram --max-running 3)`. **A parser and dry-run check, not a boot**: T3. |
| 4 | T4: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-04 | project gate 1–6 with 5b before the plan commit, pin `9085245`, the v0.6.2 image | `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`; `env ok`; both `shellcheck ok`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 7 server: 177 engine flags known)`; four `pack flags ok`; `imports ok (53 serve modules)`; no `FAIL` | 1 | the baseline |
| 2026-12-04 | T1, pin `9085245`: `shellcheck -x`; `DRY_RUN=1 ./run` with `IMAGE_OVERRIDE=stub:none` and with the v0.6.2 image; `DRY_RUN=1 ./run --single`; project gate 1–6 with 5b | lint: no output. `stub:none`: `--max-running 3`, mode `3 slots × up to 362144 (one KV pool)`. v0.6.2 image: `--parallel 3`, mode `3 slots × 362144`; `--single`: `--parallel 1`. Gate: the baseline's lines, no `FAIL` | 1 | 5b's engine words are the baseline's (`--batch 3`, `--batch 4`): nothing changes for the pinned image |
| 2026-12-04 | T2 after the owner's `./build` (log `captures/build_2026-12-04_fb5945a.log`): `docker image inspect`; the log's patch and compile lines; project gate 1–6 with 5b; step 5 with `EXTRA_ARGS=--no-such-flag` | 3,592,140,982 bytes; nine models, 532 targets in 399.3 s. `preflight ok`; `flags ok (… 142 engine flags known)`; `pack flags ok` with `--max-running 3`, `1`, `1`, `4` for `./run`, `--single`, `./run-hy4`, `./run-ink`; `imports ok (58 serve modules)`; no `FAIL`. Control: `FAIL(flags) --no-such-flag` | 1 | the gate ran with T5's launcher and gate lines already in the tree. 142 flags against 177: the engine now lists its own flags instead of the binary being scanned |
| 2026-12-04 | T3, `./run-qwen4`, read-only at 06:37 PST from the owner's running container: `docker inspect basalt`, `docker logs basalt`. The agent sent no request | image `f3d3aebd124e`, started 06:35:54 PST, no restart; words `serve /models/Qwen4-35B-A3B-NVFP4.basalt … --max-context 400000 --kv int8 --ple-io ram --max-running 3 --vision dynamic --reasoning-effort high --reasoning-budget-tokens 262144 …`. `loading the n-gram table into system ram … 20.3 GiB`; `loaded   19.4GiB 26.5s  cuda0=18.9GiB ram=0.5GiB`; `every expert is resident`; `kv       0.3/13.7GiB cuda0 elastic slots=3`; `slots 3 × up to 400000 ctx`. 9 `done` lines, 9 `end=stop`, no error line; largest prompt 32,059 tokens; 7 replies of 100 tokens or more at 408 to 546 tok/s | 1 | the first minute of one session, not a bench. No prompt near 400,000 tokens yet. The client's 256,000-token output cap makes the server limit thinking to 192,000 (`answer-room auto`), under the launcher's 262,144. Video is off: the image has no FFmpeg |

## Notes / Deviations

- The plan's first version counted upstream's check runs as 6 success and 14 skipped; the output says 5 and 15
  (corrected in T1's commit). None failed.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Move the pin to v0.7.0 once it is tagged | this pin is an unreleased commit | its own plan |
