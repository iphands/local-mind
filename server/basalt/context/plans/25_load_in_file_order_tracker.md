# Plan 25 — Local patch: the start reads the pack once, front to back — Tracker

## Overview

- Status: 43% complete (3/7 tasks)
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
6. **T4, the owner's commands** (from the project root):
   ```bash
   ./build                    # its log: captures/build_<date>_bf55f01.log
   scripts/loader-test        # loader_test from the pin + patches/, on the RTX PRO 6000; ~15 s to build, seconds to run
   ```
   Pass: the build log's `== applying 0003-load-in-file-order.patch` with no `FAILED`, and `loader_test: ok` with no
   `no CUDA device` line. *(Until 2026-12-07 this step was a one-liner whose `|| break` let a failed patch through to
   the build; the owner asked for a script instead.)*

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: the default packs follow the files that exist | `run`, `run-hy4`, `preload`, `RULES.md`, `README.md` | done | Owner's choice 2026-12-07: `./run` → `Qwen3.8-FN-UD-Q6_K_XL.basalt` (NFS); `./run-hy4` and `./preload` → `models.local/Hy4-flash-NVFP4.basalt`; `./preload`'s dry run reports a local pack and still prints its `dd`. Gate 1a/1b/1c, 2, 2b, 2c, 3, 4, 5, 5b, 6 pass, no `FAIL` (Evidence row 2); 5b: `qwen4exp takes … --max-running 3` for the new pack. Committed with the plan's own files (the plan commit alone fails gate 4). |
| 2 | T2: the patch | `patches/0003-load-in-file-order.patch`, `README.md` | done | `patches/0003-load-in-file-order.patch`, sha256 `6b554c665eb3…`: 2 files, 9 hunks, a prose header. `git apply --check` on the pin is clean and `vendor/basalt` stays clean. The Dockerfile's loop (0001, then 0003, `--fuzz=0`) applies and gives the tested files byte for byte. `loader_test` was built on the host from both trees, with no warning, and run without a card: `loader_test: ok`. The strace harness reads in file order with no step back at 1 and 4 readers, and steps back at most 8.9 MB at 2 and 8 (Evidence rows 3–5). **Not run**: the card cases (the GPU is the owner's, T4), the image's g++ 13 (T4's build). Gate 1–6 with 5b pass (Evidence row 6). |
| 3 | T3: `LOAD_ORDER` / `LOAD_THREADS` in the launchers | `lib/common.sh`, `run`, `run-hy4`, `run-ink`, `RULES.md`, `README.md` | done | `check_load_knobs` and `load_patch_note` in `lib/common.sh`. `./run`, `./run-hy4` and `./run-ink` (and so `./run-qwen4`) pass `-e BASALT_LOAD_ORDER=file` by default, and `-e BASALT_LOAD_THREADS=N` only when it is set. The mode line says `load=file`. On an image without `0003` they print a note and `load=file asked, image reads in plan order`. Refused: `LOAD_ORDER=x`, `LOAD_THREADS=0`/`65`/`abc`/`08`. The docker command differs from HEAD's by exactly that `-e` pair in all five launcher modes. Gate step 4 has a new block, and its control fires (Evidence rows 7–8). |
| 4 | T4: owner rebuild; `loader_test`'s card cases | `scripts/loader-test`, `RULES.md` (counts), `README.md`, tracker Evidence | in-progress | The owner's `./build` made `8d51390125eb` = `cu1343-sm120-bf55f01` (2026-12-07 17:54 PST), with label `ai.basalt.patches=0001-…:9749aedd8f99 0003-load-in-file-order.patch:6b554c665eb3`. `0003` applied with no offset or fuzz, and the binary carries both variable names. The gate passes on it, and the launchers now say `load=file` with no note (Evidence rows 11–12). `scripts/loader-test` (the owner asked for a script) builds and runs `loader_test` from the pin with `patches/`; the gate counts it (`9 b`). Its host-only run passes (Evidence row 10). **Still needed**: `scripts/loader-test` with the card (the owner's). |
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
| 2026-12-07 | T2: the patch from an export of the pin (`git -C vendor/basalt archive HEAD`), edited in a copy, `diff -u` of the two files; `GIT_NO_LAZY_FETCH=1 git -C vendor/basalt apply --check --verbose`; on a fresh export, `patch -p1 --fuzz=0 --no-backup-if-mismatch` of `patches/0001` then `0003` | `Checking patch src/core/loader.cpp...`, `Checking patch tests/core/loader_test.cpp...`, exit 0, `git status --porcelain` in `vendor/basalt` empty. Loop: `0001` hunks at offsets 1 and 26 (as at Plan 24), `0003` `patching file` ×2 with no offset or fuzz; `loader.cpp` and `loader_test.cpp` `cmp`-identical to the tested tree | 1 | |
| 2026-12-07 | T2: host build, CUDA 13.4 `nvcc`, g++ 16.2.1: `cmake -S <tree> -B <build> -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=ON -DBASALT_MODELS=qwen4exp`, `cmake --build … --target loader_test`; run as `CUDA_VISIBLE_DEVICES= ./loader_test`, on the tree with `0003` only and on the tree with `0001`+`0003` | both: build exit 0, `grep -ci warning` → 0; `loader_test: no CUDA device, the device cases are not run`, stderr `basalt: BASALT_LOAD_THREADS=1: every load reads with 1 threads`, `basalt: BASALT_LOAD_ORDER=file: each load reads its files once, in file order`, `loader_test: ok`, exit 0 | 1 each | the card cases (`cards_first`, the new file-order card case) need a GPU: T4 |
| 2026-12-07 | T2: the strace harness — a host-only plan of 48 blobs of 4,428,800 bytes (every other one of 96 in a 425 MB file on tmpfs, queued shuffled, `mt19937_64(11)`), one `Loader().run`, under `strace -ff -ttt -qq -y -e trace=pread64`; per-thread traces merged by entry time; a backward step is a read whose offset is below the one before | `unset (upstream)` and `order=plan` at 1 and 8: 22–23 backward steps, worst 398.6 MB back, first blobs `[68, 22, 44, 50, 70, …]`. `order=file`: threads 1 → 0 backward steps, first blobs `[0, 2, 4, 6, …]`; threads 2 → 1 step back, worst 8.9 MB; threads 4 → 0; threads 8 → 2, worst 8.9 MB | 1 each | tmpfs, not NFS: shows the order the loader asks in, not noir's speed (T5). 8.9 MB = two blobs, the reads in flight |
| 2026-12-07 | T2: the full gate (as Evidence row 2) with `patches/0003` in place; `PREFLIGHT_ONLY=1 ./build` in full | `== patch fits: 0001-buffered-io-switch.patch`, `== patch fits: 0003-load-in-file-order.patch`, the build command's `BASALT_PATCHES=0001-buffered-io-switch.patch:9749aedd8f99 0003-load-in-file-order.patch:6b554c665eb3`, `preflight ok`. Gate: `parser ok (HEAD, 2 patches: …)` (2c skips `0003`, which has no `serve/` hunk), `dry-run ok`, `flags ok (3 engine, 15 server: …)`, `pack flags ok` ×5, `imports ok (58 serve modules)`, the rest as row 2; no `FAIL` | 1 | steps 5, 5b, 6 on the `bf55f01` image without `0003`: the patch changes no flag and no `serve/` file |
| 2026-12-07 | T3: dry runs of `./run`, `./run --single`, `./run-hy4`, `./run-ink`, `./run-qwen4`; `LOAD_THREADS=4 DRY_RUN=1 ./run-hy4`; `LOAD_ORDER=plan DRY_RUN=1 ./run`; the refusals; the docker command of each mode against HEAD's launchers (`git show HEAD:…` copies in a scratch directory, same `CACHE_DIR`), word by word | each mode: `-e BASALT_LOAD_ORDER=file`, no `BASALT_LOAD_THREADS`, `load=file asked`, the note (the `bf55f01` image has no `0003`). `-e BASALT_LOAD_THREADS=4`, `load=file×4 asked`. `-e BASALT_LOAD_ORDER=plan`, `load=plan`, no note. `LOAD_ORDER=x`, `LOAD_THREADS=0`, `65`, `abc`, `08` → exit 1 with `## LOAD_… must be …`; `LOAD_THREADS=64` → exit 0. Against HEAD: `diff: > -e > BASALT_LOAD_ORDER=file` and nothing else, ×5 (48/46, 48/46, 48/46, 46/44, 64/62 words) | 1 each | |
| 2026-12-07 | T3: the new step-4 block alone, with `LOAD_ORDER=plan` exported (the control) and unset; then the full gate re-extracted from `RULES.md` | control: `FAIL(dry:load) ./run: not file order by default` and the same for `./run --single`, `./run-hy4`, `./run-ink`, `./run-qwen4`; unset: no line. Gate: no `FAIL`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, `pack flags ok` ×5, `imports ok (58 serve modules)`, the rest as row 6 | 1 each | |
| 2026-12-07 | Owner, on noir: `time dd if=/main/scratch/ai/llm/models/vllm/jesdga/Qwen3.8-FN-UD-Q6_K_XL.basalt of=/dev/null bs=16M status=progress` | `173138625260 bytes (173 GB, 161 GiB) copied, 116.967 s, 1.5 GB/s`; `real 1m56.971s`, `sys 0m38.190s` | 1 | noir-local, no network: the ceiling for a read in file order. Cache state before it unknown (noir held ~175 GB of page cache and the 2026-12-07 boots had read ~76 GB of the pack), so not a proven cold figure. Against the baseline: the 115.4 GB weight pass at this rate is ~78 s, vs ~70 MB/s (~28 min) in plan order. After it, noir likely holds most of the pack in RAM: a boot now is a **warm** one |
| 2026-12-07 | T4: `shellcheck -x scripts/loader-test` (0.11.0 at `/usr/local/bin`); `scripts/loader-test bogus`; `GPU=x scripts/loader-test`; `time GPU=none JOBS=4 scripts/loader-test` while the owner's `./build` ran | lint: clean (after `source-path=SCRIPTDIR`). Refusals: `## no arguments …`, `## GPU must be a card index or none, got 'x'.`, exit 1 each. Run: `== source: vendor/basalt at bf55f01d0`, `== applying 0001-…` (offsets 1, 26), `== applying 0003-…`, `== patches: 2 applied`, `== built:  0 warning lines`, `loader_test: no CUDA device, the device cases are not run`, `loader_test: ok`, `== exit:   0`; `real 0m13.300s`. No `/tmp/loader-test.*` left; `vendor/basalt` `status --porcelain` empty | 1 | the card run is the owner's |
| 2026-12-07 | T4: the owner's `./build` (log `captures/build_2026-12-07_bf55f01.log`); `docker image inspect`; `grep -c BASALT_LOAD_ORDER` / `BASALT_LOAD_THREADS` in the image's `/opt/basalt/bin/basalt`; the log's warning lines | `8d51390125eb`, created 17:54:36 PST, tags `cu1343-sm120`, `cu1343-sm120-bf55f01`, `latest`; `ai.basalt.ref=bf55f01d…`; `ai.basalt.patches=0001-buffered-io-switch.patch:9749aedd8f99 0003-load-in-file-order.patch:6b554c665eb3`. Log lines 50–59: `0001` at offsets 1 and 26, `== applying 0003-load-in-file-order.patch`, `patching file src/core/loader.cpp`, `… tests/core/loader_test.cpp`, no offset, fuzz or `FAILED`; `[141/551] Building CXX object …/loader.cpp.o`. Strings: 3 and 3. Warnings: 12 lines, all `nvcc` in upstream `.cu` files (`gemma4/kernels/attn_mma.cu`, `qwen4exp/kernels/hc_fp8_mix.cu`), none in `loader.cpp` | 1 | the image's g++ 13 compiled the patch |
| 2026-12-07 | T4: the full gate on `8d51390125eb`, with `scripts/loader-test` staged (before staging: `FAIL(1b) missing product bash: scripts/loader-test` — the identity guard on an untracked file); `DRY_RUN=1 ./run` | `PRODUCT_B=9 AUDIT_B=5 TOTAL_B=14`, `CLASSIFIED=16`, `shellcheck ok (product)` (9 files, `scripts/loader-test` listed), `parser ok (HEAD, 2 patches: …)`, `preflight ok`, `dry-run ok`, `flags ok (3 engine, 15 server: 143 engine flags known)`, `pack flags ok` ×5, `imports ok (58 serve modules)`; no `FAIL`. `== mode:  3 slots × up to 362144 (one KV pool), kv=int8, ple-io=ram, vision=dynamic, io=buffered, load=file, http://…`, no note | 1 each | |
| 2026-12-07 | The owner's third `./run` of the Q6_K_XL pack on the old image (`bf55f01`, `0001` only), after noir's `dd` (row 9); engine log lines from 01:52:38 UTC | n-gram 54.4 GB in 12 s (01:52:39 → :51); weights 0 → 16.6 GB in 10 s (01:52:58 → 01:53:08, ~1.6 GB/s), then 16.6 → 19.7 GB in 39 s (→ 01:53:47, ~80 MB/s); the log ends at 01:53:47 (stopped; no locked memory on cosmo at 01:54) | 1 | noir did not keep the pack after one `dd`: what came fast is about what earlier boots had read already (the n-gram table each boot; ~13.7 GB of weights read twice). Fits the kernel's two-list page cache (a page read once is evicted before one read twice); noir's file system not checked. A warm noir is not a fix for a 173 GB pack: order is |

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
| The scope check's `PATTERNS` (`RULES.md` § *Project gate*, condition (3)) omits `patches/` | A patch changes the image build (class 4), yet T2's commit scored `SCOPE_HITS=0`: under the carve-out it could skip steps 3–6. T2 ran them all, so nothing here relied on it | a RULES edit with the owner's review (a scope-surface change), Plan 25 T7 or its own |
