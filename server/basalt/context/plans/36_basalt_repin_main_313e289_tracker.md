# Plan 36 — Repin Basalt to `main` at `313e289` (v0.10.0 and 278 commits), re-fit both patches, and rebuild the image — Tracker

## Overview

- Status: 67% complete (2/3 tasks)
- Start date: 2026-12-20
- Plan: `context/plans/36_basalt_repin_main_313e289.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Test environment: host `cosmo` (Gentoo, CUDA 13.4 at
  `/opt/cuda`), RTX PRO 6000 (GPU 0).

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `36_basalt_repin_main_313e289.md`.
2. Environment: docker as yourself (the agent's session is in the `docker` group); `shellcheck`; `python3` with `jinja2`;
   the gate's `/tmp/opencode` scratch path pointed at a directory that exists.
3. Ordering: T1 → T2 → T3. **T1's edits (`versions.env`, both patches, `README.md`) stay uncommitted until the owner's
   `./build` has made the image.** First thing on resume: `git status --short .`, `docker images iphands/basalt-blackwell | grep 313e289`,
   `ls captures/ | grep 313e289`, `docker ps`, `pgrep -af 'docker build'` — the owner builds and boots without saying so.
4. **The owner's commands** (from the project root):
   ```bash
   ./build                    # ~10 min; its log: captures/build_<date>_313e289.log
   ./publish                  # if wanted
   docker stop basalt basalt-qwen4
   ./run-two                  # or the launcher wanted
   ```
5. Commit per task as `[basalt][P36][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.
6. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Open Unknowns

- None blocking. Plan Open Question 2 (buffered-io beside upstream's page-cache policy) is for T3.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to `313e289`, re-fit both patches, owner build, gate on the new image | `versions.env`, `patches/0001-buffered-io-switch.patch`, `patches/0003-load-in-file-order.patch`, `README.md` | done | The owner's `./build` of 2026-12-20 made `cu1343-sm120-313e289` (image `b8fd3798d24b`). Labels, log, `--version` `v0.10.0` and gate 1–6 with 2c and 5b as expected; both controls fail (Evidence, last row). `README.md` § *Status* and *Pins* say `313e289` |
| 2 | T2: owner boot on the new image | tracker Evidence | done | `./run-two` on `b8fd3798d24b`: both packs load with both patches active, and the second boot (2026-12-22 UTC) served 160 requests on each server, 319 `end=stop` and one cancelled (Evidence, last row) |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-20 | Before anything: `git status --short`, `docker images iphands/basalt-blackwell`, `docker ps`, `ls captures/`, `pgrep -af 'docker build'`; `git fetch origin` in `vendor/basalt`; `git log --oneline ae6bfba..313e289`, `git describe --tags`, `git branch -r --contains`; `git diff` of `CMakeLists.txt`, `pyproject.toml`, `serve/config.py`, `data/flags.toml`, `src/models/qwen4exp/flags.cpp`; `--stat` of `uv.lock`, `src/program/cli/arguments.cpp` | tree clean at `52b3b10`; `cu1343-sm120-ae6bfba` built (Plan 31 T5) and `./run-two` running on it (`basalt`, `basalt-qwen4`; recorded in Plan 35); no build running. 278 commits, `v0.10.0-278-g313e28943`, on `origin/main`. Flags: none removed, `kv-disk` and `diag-tensor-link` added; `arguments.cpp` unchanged; pillow 13.0.0 | 1 | the plan's Key Facts |
| 2026-12-20 | Both patches dry-run (`--fuzz=0`) on a `git archive` export of `313e289`; the re-fit: both applied to a second export, the three rejected hunks fitted by hand (the `DirectFile` open now in `direct_file_posix.cpp`; `<cstdlib>`/`<tuple>`/`<sys/stat.h>` around upstream's new `<utility>`; the test body after upstream's `page_cache_policy()`), `diff -u --label` against the clean export under the old headers (re-worded); the results applied to a third export | dry run: `direct_file.cpp` hunk 1 `FAILED at 718`; `loader.cpp` hunk 1 `FAILED at 14`; `loader_test.cpp` hunk 1 `FAILED at 609`; the rest fit with offsets. After: `git apply --check: both fit`, `patch --fuzz=0: both clean`, `diff -r` against the hand fit empty. `+`/`-` lines equal the old patches' except order (`0001`: the `-` open line now follows upstream's `writable` line; `0003`: the blank line in the include block) | 1 | `0001` `c5b322e36862`, 3 files; `0003` `52c59f2526ea`, 2 files |
| 2026-12-20 | With the pin and patches in the tree: `PREFLIGHT_ONLY=1 ./build`; `GPU=none scripts/loader-test` | `Check complete, no warnings found.`, tag `cu1343-sm120-313e289`, `BASALT_PATCHES=0001-buffered-io-switch.patch:c5b322e36862 0003-load-in-file-order.patch:52c59f2526ea`, `preflight ok`. `BASALT_LOAD_THREADS=1: every load reads with 1 threads`, `BASALT_LOAD_ORDER=file: each load reads its files once, in file order`, `loader_test: no CUDA device, the device cases are not run`, `loader_test: ok`, `== exit:   0` | 1 | the two no-card pinned-staging warnings as at Plan 31 |
| 2026-12-20 | Gate 0–6 with 2c and 5b on the tree with T1's edits (bash blocks of RULES.md § *Project gate* extracted, `/tmp/opencode` pointed at the session scratch) | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=13 AUDIT_B=5 TOTAL_B=18`; `env ok`; `shellcheck ok (product)`, `shellcheck ok (audit)`; 2c: pinned and patched `calls=['write'] tag_in_content=False`, `parser ok (HEAD, 2 patches: pinned call, patched call, fence tests OK)`; `preflight ok`; `dry-run ok (image: stub:none)`; 5, 5b, 6: `FAIL(…) no image for BASALT_SHA — run ./build` | 1 | 5/5b/6 fail for want of the owner's image, as expected |
| 2026-12-20 | T1 after the owner's `./build` (log `captures/build_2026-12-20_313e289.log`, image created 15:27:51 -08:00): `docker image inspect` labels; the log's patch and venv lines; `basalt --version` in the image; the full gate 1–6 with 2c and 5b (output: `captures/gate_2026-12-20_p36-t1.txt`); step 5 with `EXTRA_ARGS=--no-such-flag`, 5b with `EXTRA_ARGS='--ple-io disk'` | image `b8fd3798d24b`, `ai.basalt.ref` `313e289439f9bcc60fe0eb03a5d9c71581c76e8c`, `ai.basalt.patches` `0001-buffered-io-switch.patch:c5b322e36862 0003-load-in-file-order.patch:52c59f2526ea`; the log patches `file.hpp`, `direct_file_posix.cpp`, `file.cpp`, `loader.cpp`, `loader_test.cpp` with no offset or fuzz line, `== .venv holds what uv.lock pins`; `--version` → `v0.10.0` (untagged `main`). Gate: `env ok`, `shellcheck ok` ×2, `parser ok (HEAD, 2 patches: …)`, `preflight ok`, `dry-run ok`, `flags ok (4 engine, 16 server: 155 engine flags known)`, `pack flags ok` ×10 (every launcher and both halves of `./run-two`), `imports ok (90 serve modules)`, `server env ok (the versions uv.lock pins)`. Controls: `FAIL(flags) --no-such-flag`; `FAIL(pack-flags) ./run-hy4-flash: --ple-io disk: direct (the default) or ram` | 1 | the containers `basalt` and `basalt-qwen4` (`./run-two`) were already on `b8fd3798d24b` from 00:21 UTC 2026-12-21: T2 |
| 2026-12-20 | T2, read-only from the owner's `./run-two` containers (`basalt` started 00:21:53 UTC 2026-12-21, `basalt-qwen4` 00:22:01, both image `b8fd3798d24b`): `docker inspect`, `docker logs -t`, `storage/cache/basalt/fce2ba4b3a6d801c/engine.log` (Muse) and `2b6e2668d86e1b56/engine.log` (Qwen4); read at 00:38 UTC | Muse: `ctx=400000 kv=int8 max-running=6 kv-pool=full`, `BASALT_BUFFERED_IO=1: file reads go through the OS cache (no O_DIRECT)`, upstream's `using OS page cache (110.5 GiB available covers 16.3 GiB read + 0.0 GiB host)`, `file order: 1574 reads, 16.33 GiB from 1 file(s), 8 threads`, `loaded 16.3GiB 2.1s cuda0=16.3GiB`. Qwen4: `ple-io=ram drafter=mtp max-running=6 kv-pool=full`, `BASALT_BUFFERED_IO=1`, `file order: 22613 reads, 47.48 GiB from 1 file(s), 8 threads`, `loaded 47.5GiB 39.3s cuda0=19.4GiB ram=17.4GiB n-gram table=10.7GiB`, `kv 0.2/27.4GiB cuda0 elastic slots=6`. No request on either yet (no `end=` line) | 1 | both patches proven live on the new engine; Qwen4's load printed no page-cache line; why not is for T3 |
| 2026-12-22 | T2, read-only from the owner's second `./run-two` boot on the same image `b8fd3798d24b` (`basalt` started 01:41:04 UTC 2026-12-22, `basalt-qwen4` 01:46:37, no restarts): `docker inspect`, `docker logs`, both engine logs; read at 06:31 UTC 2026-12-23 | both with `BASALT_BUFFERED_IO=1` and `BASALT_LOAD_ORDER=file`; Muse `file order: 1574 reads, 16.33 GiB`, weights loaded 01:46:32; Qwen4 `file order: 22613 reads, 47.48 GiB`, `the cards' share is read (19.38 GiB in 438.1 s)`, weights loaded 01:54:32. Muse: 159 `end=stop`, 1 `end=cancelled` (at 122,031 written tokens), median decode 130 tok/s, largest prompt 337,965 tokens. Qwen4: 160 `end=stop`, median decode 557 tok/s, largest prompt 275,289 | 1 | both loads were far slower than the first boot's (2.1 s and 39.3 s); the cause was not looked into |

## Notes / Deviations

- New plan rather than a T6 of Plan 31: Plan 31 is closed.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `scripts/loader-test`'s card cases | not run on the card since Plan 29's image; `0003`'s device path is proven host-only | the owner's run with the GPU free |
