# Plan 28 — Repin Basalt to v0.7.3 (`fc721de`), re-fit `patches/0003`, and rebuild the image — Tracker

## Overview

- Status: 33% complete (1/3 tasks)
- Start date: 2026-12-12
- Plan: `context/plans/28_basalt_repin_v073.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Scratch exports and builds live in the
  session's scratch directory, not in the repo. Test environment: host `cosmo` (Gentoo, g++ 16.2.1, CUDA 13.4
  at `/opt/cuda`), RTX PRO 6000 (GPU 0), packs on NFS and in `models.local/`.

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `28_basalt_repin_v073.md`.
2. Environment: docker as yourself (the agent's session is in the `docker` group: `id` lists `995(docker)`);
   `shellcheck`; `python3` with `jinja2` (gate step 2c); `/mnt/noir` mounted; the gate's scratch paths pointed
   at a directory that exists.
3. Ordering: T1 → T2 → T3. **T1's `versions.env` and `patches/0003` edits stay uncommitted until the owner's
   `./build` has made the image**: gate steps 5, 5b and 6 need one. First thing on resume:
   `git status --short .`, `docker images iphands/basalt-blackwell | grep fc721de`, `ls captures/ | grep fc721de`,
   `docker ps` — the owner builds and boots without saying so.
4. **The owner's commands** (from the project root):
   ```bash
   ./build                    # ~10 min; its log: captures/build_<date>_fc721de.log
   scripts/loader-test        # with the server on :8700 stopped: loader_test's card cases on the RTX PRO 6000
   ./run-qwen4                # or the launcher he wants; then use it
   ```
5. Commit per task as `[basalt][P28][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.
6. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to `fc721de` with `patches/0003` re-fitted, owner build, gate on the new image | `versions.env`, `patches/0003-load-in-file-order.patch`, `README.md` | done | Pin `fc721de`, `patches/0003` re-fitted (`50d67a10f116…`; Evidence rows 1–7). The owner's `./build` (2026-12-12 16:38 PST) made `732d034309bb` = `cu1343-sm120-fc721de`, labels `ai.basalt.ref=fc721dec…`, `ai.basalt.patches=0001-…:9749aedd8f99 0003-load-in-file-order.patch:50d67a10f116`; `0001` applied at offsets 1, 33, 33, `0003` with none, no fuzz; the image's g++ 13 compiled `loader.cpp`; the new kernel-stack step ran (`Largest kernel stack is 768 bytes (limit 768)`); `basalt --version` → `v0.7.3` (Evidence row 8). Gate 1–6 with 5b pass on it, no `FAIL`; step 5's control fires (Evidence rows 9–10). `README.md`: Status, Pins, Build (the tag, both patch paragraphs), `./publish`'s tag. **Not shown by this task**: the re-fitted labels on a card (T2). |
| 2 | T2: owner boots on the new image; `loader_test`'s card cases | tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-12 | Before anything: `git status --short .`, `docker images iphands/basalt-blackwell`, `docker ps -a`, `pgrep -af 'docker build'`, `ls captures/` | tree clean; newest image `1e7dd216ad92` = `cu1343-sm120-7f065b4`; container `basalt` up on it since 2026-12-10; no build running; no capture newer than `build_2026-12-07_7f065b4.log` | 1 | the running boot went into Plans 26 (T2) and 27 (T2) before the pin moved |
| 2026-12-12 | `git fetch --tags origin` in `vendor/basalt`; `git cat-file -p v0.7.3`; `git rev-list --count`; `git diff --shortstat`; `git diff --stat 7f065b4 v0.7.3` over the five patched files and over `CMakeLists.txt cmake/ Dockerfile requirements.txt`; the two changelogs read in full | `v0.7.3` → `fc721de`, 653 commits on (443 to `v0.7.2`), 834 files. Patched files: `loader.cpp` 117 lines, `loader_test.cpp` 241, `file.hpp` 6, `file.cpp` 15; `direct_file.cpp` none. Build files: `CMakeLists.txt` 371 lines, `cmake/check_kernel_stack.cmake` new, `cmake/target_arch.cmake` (Windows Arm64 only), upstream's `Dockerfile` (the FFmpeg libs); `requirements.txt` none | 1 | the plan's Key Facts |
| 2026-12-12 | The patches as they were, on an export of `v0.7.3`'s five files: `patch -p1 --fuzz=0 --dry-run` | `0001`: hunks 2–4 at offsets 1, 33, 33, exit 0. `0003`: `loader.cpp` hunk 5 `FAILED at 637`, `loader_test.cpp` hunks 1 and 2 `FAILED`, exit 1 | 1 | verbatim in the plan |
| 2026-12-12 | The re-fit: two exports of `v0.7.3` (`a`, `b`); the old patch's fitting hunks applied to `b`, the rest by hand (the plan's table); `diff -u` of the two files under the old prose header. Then a fresh export `c`: `patch -p1 --fuzz=0 --no-backup-if-mismatch` of `patches/0001`, then the new `0003`; `cmp` of `c` against `b` | new `0003`: 326 lines, 12 hunks, sha256 `50d67a10f116…`; `diff -rq a b` names only `loader.cpp` and `loader_test.cpp`. On `c`: `0001` at offsets 1, 33, 33; `0003` `patching file` ×2 with no offset or fuzz; both files `cmp`-identical to `b` | 1 | |
| 2026-12-12 | Host build of `loader_test` from `c`: `cmake -S c -B c-build -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=ON -DBASALT_MODELS=qwen4exp`, `--target loader_test`; `CUDA_VISIBLE_DEVICES= ./loader_test`. Then, with the pin and the patch in the working tree, `GPU=none JOBS=12 scripts/loader-test` | both: build exit 0, 0 warning lines; `loader_test: no CUDA device, the device cases are not run`; `basalt: BASALT_LOAD_THREADS=1: every load reads with 1 threads`; `basalt: BASALT_LOAD_ORDER=file: each load reads its files once, in file order`; `loader_test: ok`; exit 0. The script: `== source: vendor/basalt at fc721dec2`, `== patches: 2 applied`, `real 0m7.1s` | 1 each | upstream's own cases pass with the patch in (the plan's order, variables unset) and `file_order`'s host cases pass (1, 3, 8 readers and two refused values, bytes exact). **Not run**: every card case (`device`, `pinned_fallback`, `cards_first`, `file_order`'s card half), which is where the re-fitted labels show; the strace order harness of Plan 25 (the sort and `take` hunks are the old ones on moved lines) |
| 2026-12-12 | With `versions.env` and `patches/0003` edited: `PREFLIGHT_ONLY=1 ./build` in full; gate step 2c with `GATE_2C_REV=v0.7.3` and `=fb5945a`; then the gate's blocks from `RULES.md` § *Project gate*, in order, on the working tree | `== vendor/basalt at fc721dec…, clean`, `== patch fits:` ×2, both bases resolve, `Check complete, no warnings found.`, `BASALT_PATCHES=0001-buffered-io-switch.patch:9749aedd8f99 0003-load-in-file-order.patch:50d67a10f116`, `preflight ok`. 2c: `parser ok (v0.7.3, 2 patches: pinned call, patched call, fence tests OK)`; control: `FAIL(2c) the pinned parser sends the call as text …`. Gate: `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=9 AUDIT_B=5 TOTAL_B=14`; `CLASSIFIED=16`; `env ok`; both `shellcheck ok`; `parser ok (HEAD, 2 patches: …)`; `preflight ok`; `dry-run ok (image: stub:none)`; `FAIL(flags) no image for BASALT_SHA — run ./build`, `FAIL(pack-flags) no image …`, `FAIL(imports) no image …` | 1 | step 4 ran on the stub image; 5, 5b and 6 wait for the build. At HEAD before the edits the full gate passed on the v0.7.1 image (Plan 26 and 27's commits of this date) |
| 2026-12-12 | The engine's rules behind launcher guards, at both pins: `git grep -c -F` of each of the 19 flags the dry runs pass; `git diff 7f065b4 v0.7.3` of the Inkling and Hy4-flash adapters; `src/models/qwen4exp/flags.cpp:82-86`; `docker run --rm --network none --entrypoint sh $CUDA_DEVEL_IMAGE -c 'ls -l /usr/local/cuda/bin/cuobjdump; cuobjdump --help'` | every flag present at both pins (counts equal but `--port`, 7 then 9); the two `--kv` rules unchanged; `--drafter: mtp, dflash2 or dmtp`. The devel image has `cuobjdump` (797,904 bytes) with `--dump-resource-usage (-res-usage)`: the build's new kernel-stack step will run | 1 | no launcher guard encodes a rule that moved; `./run-qwen4` still refuses `DRAFTER=dmtp` by its own choice (the plan's Scope) |
| 2026-12-12 | T1 after the owner's `./build` (log `captures/build_2026-12-12_fc721de.log`, 762 lines): `docker image inspect`; the log's patch, kernel-stack, `loader.cpp` and warning lines; `docker run --rm --network none --entrypoint /opt/basalt/bin/basalt <image> --version`; `grep -c` of the three variable names in the image's `/opt/basalt/bin/basalt` | `732d034309bb`, 3,729,733,169 bytes, created 16:38:52 PST; one tag, `cu1343-sm120-fc721de` (`cu1343-sm120` and `latest` are still `1e7dd216ad92`, the v0.7.1 image: `./publish` moves them). Log lines 47–57: `== applying 0001-buffered-io-switch.patch`, three files, hunks 2–4 at offsets 1, 33, 33; `== applying 0003-load-in-file-order.patch`, `patching file src/core/loader.cpp`, `… tests/core/loader_test.cpp`, no offset; no `FAILED`, no fuzz (the one `fuzz` match is the `RUN` line's own `--fuzz=0`). `[142/571] Building CXX object CMakeFiles/core.dir/src/core/loader.cpp.o`; `[509/571] Measuring qwen4exp kernel stack sizes`, `-- Largest kernel stack is 768 bytes (limit 768)`; `[568/571] Linking CXX executable /opt/basalt/bin/basalt`. Warnings: 8 lines, all `nvcc` in upstream `.cu` files (`qwen4exp/kernels/hc_fp8_mix.cu`, `gemma4/kernels/attn_mma.cu`) and their remark lines, none in `loader.cpp`. `--version` → `v0.7.3`. Strings: `BASALT_LOAD_ORDER` 3, `BASALT_LOAD_THREADS` 3, `BASALT_BUFFERED_IO` 2 | 1 | 571 build steps against v0.7.1's 551. The plan's risks 3 (the kernel-stack step) and 4 (g++ 13) did not happen |
| 2026-12-12 | T1: project gate 1–6 with 5b on that image (the blocks of `RULES.md` § *Project gate*, run in order from the project root, on this commit's tree); `DRY_RUN=1 ./run-qwen4` | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=9 AUDIT_B=5 TOTAL_B=14`; `CLASSIFIED=16`; `env ok`; both `shellcheck ok`; `parser ok (HEAD, 2 patches: pinned call, patched call, fence tests OK)`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120-fc721de)`; `flags ok (4 engine, 15 server: 149 engine flags known)`; five `pack flags ok`: `--max-running 3`, `1`, `1`, `4`, `6` for `./run`, `--single`, `./run-hy4`, `./run-ink`, `./run-qwen4` (the last with `--drafter mtp`); `imports ok (60 serve modules)`; no `FAIL`; exit 0. Dry run: `== image: …:cu1343-sm120-fc721de`, `== mode:  6 slots × up to 400000 (one KV pool), kv=int8, ple-io=ram, vision=dynamic, io=buffered, load=file, …`, no note | 1 | 149 engine flags against 144 at v0.7.1, 60 serve modules against 58. Step 5b parses each launcher's flags by its pack's own model and loads nothing |
| 2026-12-12 | T1 control: step 5 with `EXTRA_ARGS=--no-such-flag` | `FAIL(flags) --no-such-flag` | 1 | fires |

## Notes / Deviations

- The re-fit moves `file_order(f)` ahead of `cards_first(f)` in `loader_test`'s `main()`. In the v0.7.0 form it
  ran after it, where on a card its host runs would have counted against `cards_first`'s announced total. That
  order was never run on a card (Plan 25 T4's open half), so nothing observed is contradicted; it is a fix made
  while re-fitting, not a finding from a run.
- `README.md` § *Status* said "no launcher has been booted on it yet" of the v0.7.1 image until T1's commit,
  which rewrote that paragraph (the v0.7.1 image served Qwen4 from 2026-12-07; Plan 26 tracker, Evidence row 6).
  The same commit drops § *Build*'s "It is not in an image yet" of `0003`, stale since the 2026-12-07 builds.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `DRAFTER=dmtp` in `./run-qwen4` | v0.7.2 added the DMTP block drafter; it needs a pack with a `dmtp` section (`convert.py --dmtp`), which the owner's pack was not checked for | a plan of its own if the owner wants it |
| The 8-bit Qwen4 pack (`Qwen4-35B-A3B-MXFP8.basalt`) | better KLD (0.0390 against 0.0711) at ~78% of the NVFP4 pack's decode speed on the card's RTX 5090 numbers; a 96 GB card holds all of it | the owner's download; a launcher default is a plan |
| `basalt-probe` is removed in the release after 0.7.3 | Plan 05's row names `basalt-probe` suggestions as a tuning input | Plan 05, when it is revised before starting |
