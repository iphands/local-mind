# Plan 28 — Repin Basalt to v0.7.3 (`fc721de`), re-fit `patches/0003`, and rebuild the image — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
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
| 1 | T1: repin to `fc721de` with `patches/0003` re-fitted, owner build, gate on the new image | `versions.env`, `patches/0003-load-in-file-order.patch`, `README.md` | in-progress | Agent half done 2026-12-12, uncommitted: `BASALT_SHA` and its comment moved; `patches/0003` re-fitted (`50d67a10f116…`). `PREFLIGHT_ONLY=1 ./build` → both patches fit, `preflight ok`, tag `cu1343-sm120-fc721de`; `GPU=none scripts/loader-test` → `loader_test: ok`; gate 1a/1b/1c, 2, 2b, 2c, 3, 4 pass on the working tree, 5, 5b and 6 fail with `no image for BASALT_SHA` (Evidence rows 1–6). **Next: the owner's `./build`.** `README.md` is not touched yet: it describes the built image. |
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

## Notes / Deviations

- The re-fit moves `file_order(f)` ahead of `cards_first(f)` in `loader_test`'s `main()`. In the v0.7.0 form it
  ran after it, where on a card its host runs would have counted against `cards_first`'s announced total. That
  order was never run on a card (Plan 25 T4's open half), so nothing observed is contradicted; it is a fix made
  while re-fitting, not a finding from a run.
- `README.md` § *Status* still says "no launcher has been booted on it yet" of the v0.7.1 image. It is replaced
  at T1's commit, which rewrites that paragraph for the new image; until then Plan 26's tracker is right and the
  README is stale.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `DRAFTER=dmtp` in `./run-qwen4` | v0.7.2 added the DMTP block drafter; it needs a pack with a `dmtp` section (`convert.py --dmtp`), which the owner's pack was not checked for | a plan of its own if the owner wants it |
| The 8-bit Qwen4 pack (`Qwen4-35B-A3B-MXFP8.basalt`) | better KLD (0.0390 against 0.0711) at ~78% of the NVFP4 pack's decode speed on the card's RTX 5090 numbers; a 96 GB card holds all of it | the owner's download; a launcher default is a plan |
| `basalt-probe` is removed in the release after 0.7.3 | Plan 05's row names `basalt-probe` suggestions as a tuning input | Plan 05, when it is revised before starting |
