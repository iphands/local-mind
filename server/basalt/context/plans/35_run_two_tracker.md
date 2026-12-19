# Plan 35 — `./run-two`: Muse Glimmer 1.5 on :8700 and Qwen4-35B-A3B on :8710, one card — Tracker

## Overview

- Status: 33% complete (1/3 tasks)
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
| 1 | T1: `./run-two`, gate, README | `run-two`, `RULES.md`, `README.md` | done | `shellcheck -x` clean; waits for `"loaded": true` (a fix after the owner's first try, Evidence); gate 1–6 with 2c and 5b pass with `PRODUCT_B=13` and ten `pack flags ok`; both controls fire. README § *Two servers on one card* |
| 2 | T2: the owner's boot | tracker | pending | |
| 3 | T3: the rule, harvest, close | `AGENTS.md`, `context/`, SERIES | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-19 | Read: `lib/common.sh` (`refuse_busy`), the two launchers' knobs, `vendor/basalt/docs/running.md` (`--kv-pool`, elastic KV), `data/flags.toml` (`kv-pool`, `vram-reserve-mib`, `expert-cache`), the Qwen4 engine log of 2026-12-17 05:58 (`storage/cache/basalt/2b6e2668d86e1b56/engine.log`), Plan 33 T3's Muse start | `refuse_busy` checks only the given port and names; `--kv-pool full` holds `max-running × max-context` from start with flat VRAM; Qwen4 at 400,000 × 6: `expert cache 10240 slots, 16.88 GiB`, `the other 26.61 GiB of KV`, `dense_i8: 1355 MiB`, MTP `737 MiB`, reserve 544 MiB; Muse: weights 16.33 GiB, KV 6.9 KiB a position | 1 | the plan's fit estimate, about 81 GiB |
| 2026-12-19 | `DRY_RUN=1 ./run-two`; the server's `/health` handler (`vendor/basalt/serve/handler.py`, `path in ("/health", "/api/health")`) | both commands as planned: `[muse] docker run --rm --name basalt … -p 0.0.0.0:8700:8700 … --max-context 400000 … --kv-pool full`, `[qwen4] docker run --rm --name basalt-qwen4 … -p 0.0.0.0:8710:8710 … --kv-pool full`. `/health` needs no key and answers **200 while the weights load** (`"loading": true`, `"loaded": false`; 503 only before the service registers, or with `--health-loading 503`) | 1 | so a 200 is not "loaded": the first `run-two` waited for 200 |
| 2026-12-19 | The owner's first `./run-two` (pasted), on the first version | `== run-two: basalt answers on :8700 after 4s` while Muse still printed `planning weight allocation`, then Qwen4 started at once (the order the plan needs was lost); then `./run-two: line 145: syntax error near unexpected token `('`, and the EXIT trap stopped both (`== run-two: stopping basalt`, `… basalt-qwen4`, both `[server] stopping`). After: `docker ps` shows neither; GPU 0 203 MiB | 1 | the syntax error: the agent rewrote `run-two` (the `"loaded": true` fix) while bash was reading it; the file on disk parses (`bash -n`, `shellcheck -x`). The cleanup path is proven by it |
| 2026-12-19 | T1: gate 0–6 with 2c and 5b, `run-two` staged (`captures/gate_2026-12-19_p35-t1.txt`); controls: step 4's block with `KV_POOL=on`, step 5b's with `QWEN4_EXTRA_ARGS='--kv fp8'` | `PRODUCT_B=13 AUDIT_B=5 TOTAL_B=18`; `dry-run ok`; `flags ok (4 engine, 16 server: 153 engine flags known)` (16: `--kv-pool`); ten `pack flags ok`, the new `./run-two|muse: … --max-context 400000 --kv int8 --max-running 6 --kv-pool full` and `./run-two|qwen4: … --drafter mtp --max-running 6 --kv-pool full`; `imports ok (89 serve modules)`; `server env ok`; no `FAIL`. Controls: `FAIL(dry:two) not both at --max-context 400000 with --kv-pool full last`; `FAIL(pack-flags) ./run-two|qwen4: --kv fp8: invalid value; accepted: fp16 (default), int8, nvfp4, k8v4, k8v5 (experimental)` | 1 each | |

## Notes / Deviations

- Never edit a script while the owner may be running it: bash reads a script as it goes, and the owner's first `./run-two` died on the bytes that moved.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
