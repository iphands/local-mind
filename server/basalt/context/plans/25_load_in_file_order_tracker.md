# Plan 25 — Local patch: the start reads the pack once, front to back — Tracker

## Overview

- Status: 14% complete (1/7 tasks)
- Start date: 2026-12-07
- Plan: `context/plans/25_load_in_file_order.md`
- Evidence: the table below. Scratch builds and traces live in the session's scratch directory, not in the
  repo. Test environment: host `cosmo` (Gentoo, g++ 16.2.1, CUDA 13.4 at `/opt/cuda`), RTX PRO 6000 (GPU 0),
  packs on noir's NFS (`proto=rdma`).

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `25_load_in_file_order.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2` (gate step 2c); `/mnt/noir` mounted.
   For T2's host build: `PATH=/opt/cuda/bin:$PATH`, `cmake -G Ninja -DBUILD_TESTING=ON -DBASALT_MODELS=qwen4exp`
   on an **export** of the pin with the patches applied (`git -C vendor/basalt archive HEAD | tar -x -C <dir>`),
   never in `vendor/basalt`.
3. Ordering: T1 → T2 → T3 → T4 (owner build) → T5 (owner boots) → T6 (only if T5 says so) → T7. T1–T3 need no
   new image: gate steps 5, 5b and 6 run on the `bf55f01` image, which ignores the new variables.
4. Commit per task as `[basalt][P25][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**.
   Never push.
5. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: the default packs follow the files that exist | `run`, `run-hy4`, `preload`, `RULES.md`, `README.md` | done | Owner's choice 2026-12-07: `./run` → `Qwen3.8-FN-UD-Q6_K_XL.basalt` (NFS); `./run-hy4` and `./preload` → `models.local/Hy4-flash-NVFP4.basalt`; `./preload`'s dry run reports a local pack and still prints its `dd`. Gate 1a/1b/1c, 2, 2b, 2c, 3, 4, 5, 5b, 6 pass, no `FAIL` (Evidence row 2); 5b: `qwen4exp takes … --max-running 3` for the new pack. Committed with the plan's own files (the plan commit alone fails gate 4). |
| 2 | T2: the patch | `patches/0003-load-in-file-order.patch`, `README.md` | pending | |
| 3 | T3: `LOAD_ORDER` / `LOAD_THREADS` in the launchers | `lib/common.sh`, `run`, `run-hy4`, `run-ink`, `RULES.md`, `README.md` | pending | |
| 4 | T4: owner rebuild; `loader_test`'s card cases | tracker Evidence | pending | |
| 5 | T5: owner boots of the Q6_K_XL pack, cold and warm, 8 / 4 / 2 readers | tracker Evidence, launchers | pending | |
| 6 | T6 (conditional): the start timeout from the last progress | serve-side patch | pending | |
| 7 | T7: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-07 | The owner's `./run models/vllm/jesdga/Qwen3.8-FN-UD-Q6_K_XL.basalt` on `cu1343-sm120` (`bf55f01`, 0001 only), its engine log `storage/cache/basalt/8f1d260ff5098fe8/engine.log` | Engine start 00:17:00 UTC; weights 00:17:17 → 00:32:00, 62,102,646,272 of 115,430,533,632 bytes; `the engine did not report READY within 900 s`. Every counter step a multiple of 4,428,800 bytes (one expert blob). n-gram table 50.7 GiB at 4490 MB/s; `pre-filled 19134 of 19134 slots (85087 MB)`; `43.95 GiB page-locked cache complement` | 1 | The baseline: ~70 MB/s. A second start in the same log (01:05–01:07 UTC, 13.7 GB) ended early, likely Ctrl-C |
| 2026-12-07 | T1: the full gate (1–6 with 5b), its blocks taken verbatim from `RULES.md` § *Project gate*, scratch paths pointed at the session's scratch directory; at HEAD before T1, then after it | At HEAD: step 4 `FAIL(dry:default)`, `FAIL(dry:single)`, `FAIL(dry:hy4)` … (`pack not found`), 5b `FAIL(pack-flags) ./run: no pack or serve line` ×3 — the two default packs missing (T1's plan text). After T1: `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`, `PRODUCT_B=8 AUDIT_B=5 TOTAL_B=13`, `CLASSIFIED=15`, `env ok`, `shellcheck ok (product)`, `shellcheck ok (audit)`, `parser ok (HEAD, 1 patches: …)`, `preflight ok`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, `flags ok (3 engine, 15 server: 143 engine flags known)`, `pack flags ok` ×5, `imports ok (58 serve modules)`; no `FAIL` | 1 each | the agent session is in the `docker` group now (`groups=… 995(docker)`), so steps 3–6 ran here, no carve-out |

## Notes / Deviations

- 2026-12-07, before the first commit: gate step 4 failed at HEAD (two default packs missing on NFS); the
  owner chose the Q6_K_XL pack as `./run`'s default, which is a plan-level change, so it became T1 and the
  other tasks moved one number on.
- 2026-12-07: the approved outline had three tasks (patch + launchers together, owner measurement, the
  conditional timer). Here it is six, one task a commit (Rule B.2): the patch and the launchers are separate
  tasks, the owner's build is separate from his boots, and harvest is its own.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
