# Plan 35 — `./run-two`: Muse Glimmer 1.5 on :8700 and Qwen4-35B-A3B on :8710, one card — Tracker

## Overview

- Status: 100% complete (3/3 tasks)
- Start date: 2026-12-19
- Plan: `context/plans/completed/35_run_two.md`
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
| 2 | T2: the owner's boot | tracker | done | The owner's second `./run-two` (17:34 UTC, image `5b966e424051`): Muse loaded before Qwen4's container started; both KV floors held from start; Qwen4 kept all 10,240 expert slots; 83.7 GiB of 95.6 in use and flat under both at once; a short answer, a tool call and a 1,000-token reply on each, all as expected (Evidence) |
| 3 | T3: the rule, harvest, close | `AGENTS.md`, `context/`, SERIES | done | `AGENTS.md` and SERIES § *Standing Constraints*: `./run-two` is the one sanctioned pair. `distilled.md`: § *`/health` answers 200 while the weights still load…*, § *Two servers on one card…*, a dated note on § *This host: one sm_120 card, and one Basalt server per card*. `pitfalls.md`: § *Editing a script while the owner ran it…* and its index row. Re-read after writing. Moved to `completed/` |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-19 | Read: `lib/common.sh` (`refuse_busy`), the two launchers' knobs, `vendor/basalt/docs/running.md` (`--kv-pool`, elastic KV), `data/flags.toml` (`kv-pool`, `vram-reserve-mib`, `expert-cache`), the Qwen4 engine log of 2026-12-17 05:58 (`storage/cache/basalt/2b6e2668d86e1b56/engine.log`), Plan 33 T3's Muse start | `refuse_busy` checks only the given port and names; `--kv-pool full` holds `max-running × max-context` from start with flat VRAM; Qwen4 at 400,000 × 6: `expert cache 10240 slots, 16.88 GiB`, `the other 26.61 GiB of KV`, `dense_i8: 1355 MiB`, MTP `737 MiB`, reserve 544 MiB; Muse: weights 16.33 GiB, KV 6.9 KiB a position | 1 | the plan's fit estimate, about 81 GiB |
| 2026-12-19 | `DRY_RUN=1 ./run-two`; the server's `/health` handler (`vendor/basalt/serve/handler.py`, `path in ("/health", "/api/health")`) | both commands as planned: `[muse] docker run --rm --name basalt … -p 0.0.0.0:8700:8700 … --max-context 400000 … --kv-pool full`, `[qwen4] docker run --rm --name basalt-qwen4 … -p 0.0.0.0:8710:8710 … --kv-pool full`. `/health` needs no key and answers **200 while the weights load** (`"loading": true`, `"loaded": false`; 503 only before the service registers, or with `--health-loading 503`) | 1 | so a 200 is not "loaded": the first `run-two` waited for 200 |
| 2026-12-19 | The owner's first `./run-two` (pasted), on the first version | `== run-two: basalt answers on :8700 after 4s` while Muse still printed `planning weight allocation`, then Qwen4 started at once (the order the plan needs was lost); then `./run-two: line 145: syntax error near unexpected token `('`, and the EXIT trap stopped both (`== run-two: stopping basalt`, `… basalt-qwen4`, both `[server] stopping`). After: `docker ps` shows neither; GPU 0 203 MiB | 1 | the syntax error: the agent rewrote `run-two` (the `"loaded": true` fix) while bash was reading it; the file on disk parses (`bash -n`, `shellcheck -x`). The cleanup path is proven by it |
| 2026-12-19 | T1: gate 0–6 with 2c and 5b, `run-two` staged (`captures/gate_2026-12-19_p35-t1.txt`); controls: step 4's block with `KV_POOL=on`, step 5b's with `QWEN4_EXTRA_ARGS='--kv fp8'` | `PRODUCT_B=13 AUDIT_B=5 TOTAL_B=18`; `dry-run ok`; `flags ok (4 engine, 16 server: 153 engine flags known)` (16: `--kv-pool`); ten `pack flags ok`, the new `./run-two|muse: … --max-context 400000 --kv int8 --max-running 6 --kv-pool full` and `./run-two|qwen4: … --drafter mtp --max-running 6 --kv-pool full`; `imports ok (89 serve modules)`; `server env ok`; no `FAIL`. Controls: `FAIL(dry:two) not both at --max-context 400000 with --kv-pool full last`; `FAIL(pack-flags) ./run-two|qwen4: --kv fp8: invalid value; accepted: fp16 (default), int8, nvfp4, k8v4, k8v5 (experimental)` | 1 each | |
| 2026-12-19 | T2, read-only after the owner's second `./run-two` ("Both loaded can you smoke test them"): `docker ps`, `docker inspect` (start times), `/health` on both ports, both start blocks (`storage/cache/basalt/fce2ba4b3a6d801c/engine.log`, `…/2b6e2668d86e1b56/engine.log`), `docker logs`, `nvidia-smi`, `free -g` | both on `5b966e424051`. Order: Muse `loaded 16.3GiB 2.3s` at 17:34:53.06, Qwen4's container started 17:34:54.33. `/health`: both `loaded: True`, `max_context: 400000`, images on. Muse: `--kv-pool full: 16.62 GiB of KV held from start, never trimmed`, `60928 MiB of VRAM free with everything loaded`. Qwen4: `expert cache auto: 56.13 GiB free … -> 10240 slots`, `pre-filled 10240 of 10240 slots`, `the KV floor's 27902 MiB fit the room beside the expert cache: the placement is as without it`, `--kv-pool full: 27.25 GiB of KV held from start, never trimmed`, `11612 MiB of VRAM free with everything loaded`; server `loaded 47.5GiB 43.2s cuda0=19.4GiB ram=17.4GiB n-gram table=10.7GiB`, `kv 0.2/27.4GiB cuda0 elastic slots=6 ceiling=2400000`. GPU 0 85,696 MiB of 97,887 (83.7 of 95.6 GiB); host 71 GiB available | 1 boot | inside the plan's 80–85 GiB; with Qwen4 alone its expert cache saw 90.94 GiB free (2026-12-17), here 56.13 |
| 2026-12-19 | T2 smoke test (scratch `smoke.py`, `/v1/chat/completions`, `reasoning_effort` low): "What is 17*23?" and a `get_weather` tool turn on each port; then a 600-word story on both at once, `nvidia-smi` every 2 s during it | Muse: `391` in 0.2 s, `finish=stop`; `finish=tool_calls` `get_weather {"city": "Paris", "unit": "c"}`. Qwen4: `391` in 0.5 s; `finish=tool_calls`, the same call. Both at once: Muse 1,052 tokens in 7.9 s (`tg=1052 134.2t/s acc=10%`), Qwen4 1,014 in 4.3 s (`tg=1014 243.1t/s acc=59%`), both `end=stop`. VRAM during: 85,748–85,779 MiB (31 MiB of movement). No error or traceback line in either log | 1 each | Muse's prose drafts accept little (upstream: 13 % in prose), and the card is shared |

## Notes / Deviations

- Never edit a script while the owner may be running it: bash reads a script as it goes, and the owner's first `./run-two` died on the bytes that moved.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
