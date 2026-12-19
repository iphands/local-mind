# Plan 29 — Repin Basalt to v0.8.0 (`bb70ebe`): the server's venv from `uv.lock`, the gate's model check without a card, and rebuild the image — Tracker

## Overview

- Status: 50% complete (2/4 tasks)
- Start date: 2026-12-15
- Plan: `context/plans/29_basalt_repin_v080.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Test environment: host `cosmo` (Gentoo, g++ 16,
  CUDA 13.4 at `/opt/cuda`), RTX PRO 6000 (GPU 0), driver 620.85.02, packs on NFS and in `models.local/`.

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `29_basalt_repin_v080.md`.
2. Environment: docker as yourself (the agent's session is in the `docker` group); `shellcheck`; `python3` with `jinja2`;
   `/mnt/noir` mounted; the gate's scratch paths pointed at a directory that exists.
3. Ordering: T1 → T2 → T3 → T4. **T2's edits stay uncommitted until the owner's `./build` has made the image.** First thing on
   resume: `git status --short .`, `docker images iphands/basalt-blackwell | grep bb70ebe`, `ls captures/ | grep bb70ebe`,
   `docker ps` — the owner builds and boots without saying so.
4. **The owner's commands** (from the project root):
   ```bash
   ./build                    # ~10 min; its log: captures/build_<date>_bb70ebe.log
   docker stop basalt
   scripts/loader-test        # loader_test's card cases on the RTX PRO 6000; paste its last lines
   ./run-qwen4-35b-a3b        # or the launcher wanted (renamed at Plan 34); then use it
   ```
5. Commit per task as `[basalt][P29][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.
6. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: gate steps 2c, 5b and 6 work on v0.8.0 | `context/plans/RULES.md` | done | 2c exports `data/`; 5b hides the cards (`NVIDIA_VISIBLE_DEVICES=void`) and passes on the exact no-card message; 6 asks `serve.doctor.environment_problems()` when the image has it. On v0.7.3 every line is what it was and the controls fire (Evidence, last row). 5b's new branch and 6's new check meet a real v0.8.0 image at T2. |
| 2 | T2: repin to `bb70ebe`, owner build, gate on the new image | `versions.env`, `Dockerfile`, `patches/0003-load-in-file-order.patch`, `scripts/loader-test`, `run`, `run-hy4`, `run-ink`, `README.md` | done | The owner's `./build` of 2026-12-16 made `cu1343-sm120-bb70ebe` (image `2c337cbfad7e`). Labels, log, `--version`, `doctor` and gate 1–6 with 5b as expected; both controls fail (Evidence, last row). `README.md` § *Status* says v0.8.0. |
| 3 | T3: owner boots on the new image; `loader_test`'s card cases | tracker Evidence | in-progress | Half recorded: `./run-qwen4` on `cu1343-sm120-bb70ebe` (`--version` `v0.8.0`), started 2026-12-17 05:58 UTC, 1,211 requests in 36 h, 1,208 `end=stop`, 3 `end=cancelled` (Evidence, 2026-12-18). Still open: `scripts/loader-test` on the card (owner); `./run`, `./run-hy4`, `./run-ink` not booted on it. Recorded before Plan 31 moved the pin |
| 4 | T4: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-15 | Before anything: `git status --short .`, `docker images`, `docker ps`, `pgrep -af 'docker build'`; the full gate at `3cb220e` with Plan 28's record | tree clean; container `basalt` on `cu1343-sm120-fc721de`; no build running; gate 1–6 with 5b pass on that image | 1 | the running boot went into Plan 28 (T2, `8e239a8`) before the pin moved |
| 2026-12-15 | `git fetch --tags origin` in `vendor/basalt`; the two patches dry-run on an export of `v0.8.0` | `0001`: offsets 1, 33, 33, exit 0. `0003`: `loader.cpp` fits at offset 4; `loader_test.cpp` hunk 1 `FAILED at 1051`, exit 1 | 1 | the plan's Pre-Identified section |
| 2026-12-15 | The re-fit: the old patch's `loader.cpp` hunks and its `file_order` test on one export, `diff -u` against a second; both patches on a third, `cmp`; `loader_test` built there with `-DBASALT_PYTHON_ENV=OFF`. Then, with the pin and patch in the tree, `GPU=none scripts/loader-test` and `PREFLIGHT_ONLY=1 ./build` | `0003` is `564b3165b3dd…`, 12 hunks; no offset or fuzz; files identical. Both builds exit 0, 0 warning lines; `loader_test: no CUDA device, the device cases are not run`, `loader_test: ok`. Preflight: `vendor/basalt at bb70ebec…, clean`, `patch fits` ×2, both bases resolve, `Check complete, no warnings found.`, `preflight ok` | 1 each | not run: the card cases (T3), the image build and so the venv step (T2) |
| 2026-12-15 | The five dry runs' words through `v0.8.0`'s `serve.config.parse_settings`, then each engine word against `data/flags.toml` (`models`, `except`) and the model's `--kv` list | all five `OK`; `./run-qwen4`: `--max-context 400000 --kv int8 --ple-io ram --drafter mtp --max-running 6`, effort `xhigh`, budget 262144 | 1 | the server's parser and the table, on the host; not the binary |
| 2026-12-15 | Gate on the tree with T1's and T2's edits; `serve.doctor.environment_problems()` of the exported tree under the host's Python, as a control | `env ok`; both `shellcheck ok`; `parser ok (HEAD, 2 patches: …)`; `preflight ok`; `dry-run ok (image: stub:none)`; `FAIL(flags)`, `FAIL(pack-flags)`, `FAIL(imports)`: `no image for BASALT_SHA — run ./build`. The control names the missing and different packages, exit 1 | 1 | 5, 5b, 6 wait for the build |
| 2026-12-15 | Which drafter, from the owner's engine logs (`storage/cache/basalt/{d166f687…,d4e8fe9a…,2b6e2668…}/engine.log`): per start, replies of 200 tokens or more, median decode tok/s | DFlash 2, v0.7.0: 476 (1,373 replies), 493 (1,002), 466 (154). MTP, v0.7.1: 537 (851), 493 (1,840), 521 (1,028); v0.7.3: 547 (531), 587 (493), 557 (20). Drafts accepted 67–70 % throughout | 9 starts | engines, KV formats (one MTP session ran `fp16`) and requests differ: no A/B |
| 2026-12-15 | T1: step 2c with `GATE_2C_REV` `v0.8.0`, `v0.7.3`, `fb5945a`; before the pin moved, the full gate on `cu1343-sm120-fc721de` with the new 5b and 6; 5b with `EXTRA_ARGS` `--ple-io disk`, `--kv bogus`, `--slot-full-context`; `v0.8.0`'s `model_plan` on a stand-in for the engine's no-card answer | 2c: `parser ok` on both tags; `fb5945a`: both `FAIL(2c)` lines. Before the fix, at `v0.8.0`: `FileNotFoundError … data/flags.toml`. Gate: five `pack flags ok`, `imports ok (60 serve modules)`, `server env: not checked, this engine has no serve.doctor (before v0.8.0)`, no `FAIL`. Controls: `./run-hy4: --ple-io disk: direct (the default) or ram` and `./run-ink: unknown argument: --ple-io`; `--kv bogus` refused for `./run-hy4` and `./run-ink`; `--slot-full-context` refused for all five. `model_plan` raises `gpu 0: CUDA sees 0 of the 1 GPUs chosen`, equal to the text 5b takes | 1 | 2c's `data/` export came after that full gate run; 2c itself was re-run on both tags. v0.7.3's parse lets a bad `--kv` or `--ple-io` value through for `qwen4exp`; v0.8.0 checks its `--kv` in `finish_flags` |
| 2026-12-16 | T2 after the owner's `./build` (log `captures/build_2026-12-16_bb70ebe.log`): `docker image inspect` labels; the log's patch, uv and venv lines; `basalt --version` and `basalt doctor` in the image; the full gate 1–6 with 5b; step 5 with `EXTRA_ARGS=--no-such-flag`, 5b with `EXTRA_ARGS='--ple-io disk'` (output: `captures/gate_2026-12-16_p29-t2.txt`) | image `2c337cbfad7e`, `ai.basalt.ref` `bb70ebecd4fa0a0413aceaa42922f36b3fe810b7`, `ai.basalt.patches` `0001-buffered-io-switch.patch:9749aedd8f99 0003-load-in-file-order.patch:564b3165b3dd`. Log: `0001` hunks at offsets 1, 33, 33, `0003` with none; `Python environment /opt/basalt/.venv, made by …/uv/0.12.19/…`, `Installed 9 packages`, `== .venv holds what uv.lock pins`. `--version` `v0.8.0`; doctor: `cuBLAS 13.8.0 (/usr/local/cuda/lib64/libcublas.so.13)`, `Python 3.12.3 (/opt/basalt/.venv/bin/python) with the packages uv.lock pins`. Gate: `INTERPRETER bash=5.3.20(1)-release python=3.14.10`, `PRODUCT_B=10 AUDIT_B=5`, `env ok`, both `shellcheck ok`, `parser ok (HEAD, 2 patches …)`, `preflight ok`, `dry-run ok`, `flags ok (4 engine, 15 server: 150 engine flags known)`, six `pack flags ok`, `imports ok (86 serve modules)`, `server env ok (the versions uv.lock pins)`, no `FAIL`, exit 0. Controls: `FAIL(flags) --no-such-flag`; `FAIL(pack-flags)` for `./run-hy4` and `./run-deepseek` (`--ple-io disk: direct (the default) or ram`) and `./run-ink` (`unknown argument: --ple-io`) | 1 | 5b lets `--ple-io disk` through for `./run`, `./run --single` and `./run-qwen4` (qwen4exp), as at T1 on v0.7.3. Not run: the card cases of `loader_test` and the boots (T3) |
| 2026-12-18 | T3, read-only from the owner's running container `basalt`: `docker inspect` (image, command), `basalt --version` in it, `docker logs basalt` (every `done` line), the start in `storage/cache/basalt/2b6e2668d86e1b56/engine.log` (from line 45695, the planning line of 12-17 05:58:28) | image `sha256:2c337cbfad7e…` (= `cu1343-sm120-bb70ebe`), `v0.8.0`; `serve /models/Qwen4-35B-A3B-NVFP4.basalt … --max-context 400000 --kv int8 --ple-io ram --max-running 6 … --drafter mtp`. Start: `loaded 30.6GiB 60.2s cuda0=19.4GiB ram=0.5GiB n-gram table=10.7GiB`, `kv 0.6/27.8GiB cuda0 elastic slots=6`; engine log `BASALT_LOAD_ORDER=file`, `file order: 22613 reads, 47.48 GiB from 1 file(s), 8 threads`, every share reaches its total (`cuda0 20804346368 20804346368`, `ram 540344320 540344320`, `n-gram table 11520258048 11520258048`, `weights 32864948736 32864948736`); `mtp: draft layer loaded, 737 MiB`. Requests: 1,211 `done`, 1,208 `end=stop`, 3 `end=cancelled`; replies of 200 tokens or more: 858, median decode 569.6 tok/s; median `acc` 72 %. No error lines beyond the start's two expected warnings (no API key, no AVX-512) | 1 start | v0.7.3's medians were 547, 587, 557 (row of 2026-12-15): within the session-to-session spread. Not run: the card cases of `loader_test` |

## Notes / Deviations

- The gate's words "no `--gpus` flag is passed" (step 5b) were taken to mean no card. On this host they did not: see the plan's
  Key Facts. Steps 5 and 6 still run with the cards visible; neither opens one.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| The 8-bit Qwen4 pack (`Qwen4-35B-A3B-MXFP8.basalt`, 61.9 GB) | KLD 0.0390 against the NVFP4 pack's 0.0711, slower; a 96 GB card holds every expert. 0.8.0 speeds its batches at 16 and 32 requests by 2.1% | the owner's download; a launcher default is a plan |
| An MTP draft vocabulary of 24,000 tokens | 0.8.0's converter writes it (`8f40811ce`); the published pack still has the old list (`draft head over 106568 tokens` in the owner's log). Upstream gives no speed figure | upstream's next pack, or a plan if wanted |
| `--kv-pool full` for `./run-qwen4` | holds about 27.8 GiB of KV from the start, so another program on the card cannot take the pool's room; upstream measured no change in speed | the owner's try with `EXTRA_ARGS='--kv-pool full'`; a default is a plan |
| A/B the two drafters on this card | the numbers here and on the card are from separate runs | Plan 27's follow-up; Plan 05 |
