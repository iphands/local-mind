# Plan 32 — Mistral 5 Nano Preview launcher: `./run-m5` — Tracker

## Overview

- Status: 50% complete (2/4 tasks)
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
| 1 | T1: `./run-m5`, gate checks, README | `run-m5`, `RULES.md`, `README.md` | done | Gate 1–6 with 2c and 5b pass with `PRODUCT_B=11` and a seventh `pack flags ok` line; both controls fire (Evidence, 2026-12-18) |
| 2 | T2: other launchers point at `./run-m5` | `run`, `run-hy4`, `run-ink`, `run-deepseek` | done | A `mistral5` arm in each; gate step 4 checks all four on the synthetic and the real pack; README's three refusal lines. Gate 1–6 with 2c and 5b pass (Evidence) |
| 3 | T3: the owner's boot | tracker | pending | owner |
| 4 | T4: harvest and close | `context/`, SERIES | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-18 | `DRY_RUN=1 ./run-m5` (the real pack; the v0.8.0 server still on `:8700`) | `== (DRY_RUN) a real run would refuse: :8700 or the GPU is busy`; `== mode:  6 slots × up to 1048576 (one KV pool), kv=fp8, effort=max, vision=dynamic, io=buffered, load=file, …`; `serve /models/Mistral-5-Nano-Preview-MXFP4.basalt … --gpu 0 --max-context 1048576 --kv fp8 --max-running 6 --vision dynamic --reasoning-effort max --temperature 1.0 --top-p 1.0 --top-k 0 --min-p 0.005 --presence-penalty 0 --repetition-penalty 1.0`; `== (DRY_RUN) nothing started`; rc 0. `--single`: `1 slot × 1048576`, `--max-running 1` | 1 | `shellcheck -x run-m5` clean before `git add` |
| 2026-12-18 | The pack, read on the host: `pack_declared_bytes`, `stat`, `pack_arch`, `pack_sections`, `pack_expert_types`, its `meta` section | 59214119810 bytes, whole; `mistral5`; experts 46.22 GiB (type 39), gguf 8.90 GiB; `general.sampling.temp` 1.0, `top_p` 1.0, `min_p` 0.005 (no `top_k`); `mistral5.context_length` 1048576, `expert_count` 512, `expert_used_count` 10, `expert_layer_count` 28 | 1 | download finished 09:58 PST |
| 2026-12-18 | Gate 0–6 with 2c and 5b (`captures/gate_2026-12-18_p32-t1.txt`), `run-m5` staged | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=11 AUDIT_B=5 TOTAL_B=16` (product list includes `run-m5`); `env ok`; both `shellcheck ok`; `parser ok (HEAD, 2 patches: …)`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (4 engine, 15 server: 152 engine flags known)`; seven `pack flags ok`, the new one `./run-m5: the model of the pack takes --max-context 1048576 --kv fp8 --max-running 6; no card, no plan`; `imports ok (88 serve modules)`; `server env ok`; no `FAIL`, exit 0 | 1 | |
| 2026-12-18 | Controls: step 4 with `EFFORT=high` exported; step 5b with `EXTRA_ARGS='--kv fp16'`; by hand, 5b's logic with `--ple-io ram`, `--spec 0`, `--vision cpu` | step 4: `FAIL(dry:m5) missing: --reasoning-effort max`, `FAIL(dry:m5-default) missing: --reasoning-effort max` (and `FAIL(dry:qwen4) missing: --reasoning-effort xhigh`, which reads the same variable). 5b: `FAIL(pack-flags) ./run-m5: --kv fp16: invalid value; accepted: fp8 (default), int8`, the other six lines ok. By hand: `--ple-io ram` → `unknown argument: --ple-io`; `--spec 0` and `--vision cpu` pass the parse (`--vision` is the server's, refused at start; the launcher refuses `VISION=cpu` itself) | 1 each | |
| 2026-12-18 | T2, the Pre-Identified commands after the edit: `DRY_RUN=1 ./<l> <the Mistral pack>` for `run`, `run-hy4`, `run-ink`, `run-deepseek`, `run-qwen4` | each rc 1, last line `##   serve it with ./run-m5 instead.` (`./run` and `./run-qwen4`: `… is a Mistral 5 Nano pack; it refuses the Flash-Next flags ./run passes (--ple-io).`) | 1 | before T2: `./run` printed a docker command with `--kv int8 --ple-io ram` (plan § Pre-Identified) |
| 2026-12-18 | Gate 0–6 with 2c and 5b after T2 (`captures/gate_2026-12-18_p32-t2.txt`) | `PRODUCT_B=11`, `env ok`, both `shellcheck ok`, `parser ok (HEAD, 2 patches: …)`, `preflight ok`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)` (no `FAIL(dry:m5-pointer)`), `flags ok (4 engine, 15 server: 152 engine flags known)`, seven `pack flags ok`, `imports ok (88 serve modules)`, `server env ok`; exit 0 | 1 | no separate control for the pointer loop: the pre-T2 output above is the case it would catch |

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
