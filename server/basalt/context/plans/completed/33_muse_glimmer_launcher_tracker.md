# Plan 33 — Muse Glimmer 1.5 launcher: `./run-muse` — Tracker

## Overview

- Status: 100% complete (4/4 tasks)
- Start date: 2026-12-19
- Plan: `context/plans/completed/33_muse_glimmer_launcher.md`
- Evidence: this tracker's Evidence table; gate output in `captures/` (gitignored). Gate run by the agent on this host
  (docker reachable), image `iphands/basalt-blackwell:cu1343-sm120` = `cu1343-sm120-ae6bfba` (v0.10.0)

## Resume Instructions

1. Read `CLAUDE.md`, `context/plans/RULES.md` (in full), then `33_muse_glimmer_launcher.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2`; `/mnt/noir` mounted. The gate blocks write to
   `/tmp/opencode/`: run them with that path pointed at a scratch directory.
3. Ordering: T1 → T2 → T3 (the owner's boot, already running from 2026-12-19 16:50 UTC) → T4. First thing on resume: `docker ps`.
4. Commit per task as `[basalt][P33][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `./run-muse`, gate checks, README | `run-muse`, `RULES.md`, `README.md` | done | `run-muse` as booted (sha256 `6203305e763a`, unchanged). Gate 1–6 with 2c and 5b pass with `PRODUCT_B=12` and an eighth `pack flags ok` line; both controls fire (Evidence). README intro and § *Muse Glimmer 1.5* |
| 2 | T2: other launchers point at `./run-muse` | `run`, `run-hy4`, `run-ink`, `run-deepseek`, `run-m5` | done | A `museglimmer` arm in each; gate step 4 checks all five on the synthetic and the real pack; README's three refusal lines. Gate 1–6 with 2c and 5b pass (Evidence) |
| 3 | T3: the owner's boot | tracker | done | Started 16:50:22 UTC on the T5 image with the file T1 committed. Every confirm criterion met: the start line as expected, file-order load, DFlash 2 on (`verify-window=16`), 67 requests `end=stop`, 64 tool calls parsed with no `<atem:` in `content` (Evidence, 16:59 UTC) |
| 4 | T4: harvest and close | `context/`, SERIES | done | `distilled.md`: § *Muse Glimmer 1.5 on this card…*; the tool-call finding shared with Plan 32 (§ *A tool call logs as `end=stop`…*). Open Questions 1 (`int8` against `nvfp4`) and 2 (`EFFORT=xhigh`) stay as written: nothing measured, and the owner kept the default through Plan 35. Moved to `completed/` |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-19 | The pack, read on the host: `pack_declared_bytes`, `stat`, `pack_arch`, `pack_sections`, its `meta` section; the model card through a fetch | 19307681408 bytes, whole; `museglimmer`; `gguf` 17.95 GiB; `general.sampling.temp` 1.0, `top_p` 0.95, `top_k` 64; `museglimmer.context_length` 1048576; DFlash `block_size` 16, 5 blocks. Card: no flags or sampling; "Needs Basalt 0.10.0 or later"; quality at `--kv int8` | 1 | download finished 08:46 PST |
| 2026-12-19 | `IMAGE_OVERRIDE=…0a44663 DRY_RUN=1 ./run-muse` (no T5 image yet), `--single`; refusals of `KV=k8v4`, `EFFORT=max`, `VISION=cpu`, `PARALLEL=65`, `MAX_CONTEXT=1048577`; the Mistral pack | `== mode:  6 slots × up to 1048576 (one KV pool), kv=int8, effort=xhigh, vision=dynamic, io=buffered, load=file, …`; `serve /models/Muse-Glimmer-1.5-30B-NVFP4.basalt … --gpu 0 --max-context 1048576 --kv int8 --max-running 6 --vision dynamic --reasoning-effort xhigh --temperature 1.0 --top-p 0.95 --top-k 64 --min-p 0 --presence-penalty 0 --repetition-penalty 1.0`; `--single`: `1 slot × 1048576`, `--max-running 1`; each of the five refused; the Mistral pack → `serve it with ./run-m5 instead.` | 1 | `shellcheck -x run-muse` clean |
| 2026-12-19 | Gate step 5b's block, by hand, over `./run-muse` and `./run-muse --single` on the T5 image (`5b966e424051`); with `EXTRA_ARGS` `--kv k8v5`, `--spec 17`, `--ple-io ram` | `pack flags ok (./run-muse: the model of the pack takes --max-context 1048576 --kv int8 --max-running 6; no card, no plan)`, `--single` the same with 1. Controls: `--kv k8v5: invalid value; accepted: fp16 (default), fp8, int8, nvfp4`; `--spec 17: 0 (off) to 16`; `unknown argument: --ple-io` | 1 each | |
| 2026-12-19 | T3, read-only from the owner's container `basalt` (started 16:50:22 UTC, three minutes in): `docker inspect`, `docker logs -t`, `storage/cache/basalt/fce2ba4b3a6d801c/engine.log`, `nvidia-smi`, `free -g`, `GET /api/monitor` and `?id=` | image `5b966e424051` (T5's); start line `ctx=1048576 kv=int8 max-running=6 verify-window=16 temp=1.0 top_p=0.95 top_k=64 vision=gpu0`; `video on, FFmpeg 6 (libavformat 60.16.100)`. Engine: `BASALT_BUFFERED_IO=1`; `drafter: DFlash 2, 5 layers, blocks of 16, 1.74 GiB on the card`; `image encoder: 1.62 GiB staged in page-locked RAM, a request's pictures take 0.72 GiB of the card while they are read`; `VRAM reserve: 1024 MiB`; `weights: 16.33 GiB of NVFP4 on the card … context 1048576 x 6 sessions, int8 KV`; `file order: 1574 reads, 16.33 GiB from 1 file(s), 8 threads`; `loaded 16.3GiB 4.3s`; `KV pool: 74.94 GiB … 11377436 positions in all (6.9 KiB each)`; `77942 MiB of VRAM free with everything loaded`. `nvidia-smi` 19872 MiB used on GPU 0. First 26 requests (all with tools): all `end=stop`, no error line; 26 tool calls parsed (`read` 7, `shell` 6, `edit` 5, `todowrite` 4, `write` 3, `glob` 1), 0 with `<atem:` in the content; replies of ≥200 tokens: 9, decode median 345.2 tok/s (201.7–824.3); short tool turns 540–918 tok/s; first prompt 26,845 tokens read at 11,619 tok/s | 1 start | the KV pool's 74.94 GiB is not all in use: the card shows 19.9 GiB; the pool's cells come as slots fill them |
| 2026-12-19 | T1: gate 0–6 with 2c and 5b after the `RULES.md` edits (1b count and identity list, step 2's comment, a step 4 block, the `LOAD_ORDER` loop, steps 5 and 5b), `run-muse` staged (`captures/gate_2026-12-19_p33-t1.txt`) | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=12 AUDIT_B=5 TOTAL_B=17`; `env ok`; both `shellcheck ok`; `parser ok (HEAD, 2 patches: …)`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (4 engine, 15 server: 153 engine flags known)`; eight `pack flags ok`, the new one `./run-muse: the model of the pack takes --max-context 1048576 --kv int8 --max-running 6; no card, no plan`; `imports ok (89 serve modules)`; `server env ok`; no `FAIL`, exit 0 | 1 | |
| 2026-12-19 | Controls: step 4's block with `EFFORT=high` exported; step 5b's with `EXTRA_ARGS='--kv k8v5'` | step 4: `FAIL(dry:muse) missing: --reasoning-effort xhigh`, `FAIL(dry:muse-default) missing: --reasoning-effort xhigh` (and `m5`, `m5-default`, `qwen4`, which read the same variable). 5b: `FAIL(pack-flags) ./run-muse: --kv k8v5: invalid value; accepted: fp16 (default), fp8, int8, nvfp4`, and `./run-hy4`, `./run-ink`, `./run-deepseek`, `./run-m5` each with its own accepted list | 1 each | |
| 2026-12-19 | T2, the Pre-Identified commands after the edit: `DRY_RUN=1 ./<l> <the Muse pack>` for `run`, `run-hy4`, `run-ink`, `run-deepseek`, `run-m5`, `run-qwen4` | each rc 1, last line `##   serve it with ./run-muse instead.` (`./run` and `./run-qwen4`: `… is a Muse Glimmer 1.5 pack; it refuses the Flash-Next flags ./run passes (--ple-io).`); `shellcheck -x` clean on the five | 1 | before T2: `./run` printed a docker command, the others `not a … pack (architecture 'museglimmer', …)` (plan § Pre-Identified) |
| 2026-12-19 | Gate 0–6 with 2c and 5b after T2 (`captures/gate_2026-12-19_p33-t2.txt`) | `PRODUCT_B=12`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)` (no `FAIL(dry:muse-pointer)`), `flags ok (4 engine, 15 server: 153 engine flags known)`, eight `pack flags ok`, `imports ok (89 serve modules)`, `server env ok`; no `FAIL`, exit 0 | 1 | no separate control for the pointer loop: the pre-T2 output is the case it would catch |
| 2026-12-19 | T3, the same container read-only at 16:59:52 UTC (nine minutes in): `docker logs -t basalt`, `nvidia-smi`, `free -g`, `GET /api/monitor` and `?id=` for its 68 kept requests | 67 done, all `end=stop`, no error or traceback line, no warning but `no api key`. Replies of ≥200 tokens: 30, decode median 318.5 tok/s (163.8–824.3), drafts accepted median 30 %; longest prompt 75,085 tokens (most reuse the previous turn's cache; one read of ≥8K new tokens, 26,845 at 11,619 tok/s). Monitor: 68 requests, all offered tools, 64 tool calls parsed (`shell` 22, `write` 12, `edit` 11, `read` 9, `todowrite` 8, `grep` 1, `glob` 1), 0 with `<atem:` in the content. GPU 0 20141 MiB used; host 105 GiB available | 1 boot | upstream's 5090 conversation figure is 292 tok/s at `--kv int8`; another card and other prompts, so within noise by T3's terms |

## Notes / Deviations

- The owner booted `./run-muse` (16:50:22 UTC) before T1's commit, on the file as written at 16:49:54 UTC (sha256 `6203305e763a`).

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
