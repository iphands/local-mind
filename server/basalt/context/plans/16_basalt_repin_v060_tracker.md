# Plan 16 — Repin Basalt to v0.6.0: the pin, the build flag, the patch and the slot flag — Tracker

## Overview

- Status: 25% complete (1/4 tasks)
- Start date: 2026-11-28
- Plan: `context/plans/16_basalt_repin_v060.md`
- Evidence: the table below; build logs in `captures/build_<date>_<sha7>.log` (gitignored); boots
  read by the agent from the owner's running container. Test environment: host `cosmo`, RTX PRO 6000
  (GPU 0), the packs on NFS (`/mnt/noir/scratch/ai/llm/models/vllm/jesdga/`).

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `16_basalt_repin_v060.md`.
2. Environment: docker as yourself (no `sudo`); `shellcheck` 0.11.0 on `PATH`; `/mnt/noir` mounted.
   The gate's scratch files default to `/tmp/opencode/`, which does not exist in every shell — create
   it or point the two paths at a directory that does. `GIT_NO_LAZY_FETCH=1` on every probe of
   `vendor/basalt` (a `blob:none` clone).
3. Ordering: T1 → T2 → T3 → T4. T1 commits at the old pin. **T2 commits nothing until the owner's
   `./build` has produced the image**: its seven files (`versions.env`, `patches/0001`, `run`,
   `run-hy4`, `run-ink`, `RULES.md`, and `README.md` last) stay dirty together, because none passes
   the gate without the others and the image. If you find them dirty, that is this task in
   progress, not stray edits — read `git diff` before touching anything.
4. Commit per task as `[basalt][P16][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `Dockerfile` passes `-DBASALT_MODELS=all` | `Dockerfile` | done | One word on the configure line and a comment saying why. At the pin this commit is made on (`400b411`) the word is the default, so the recipe builds what it built; at v0.6.0 the configure stops without it. The Dockerfile lint (`Check complete, no warnings found.`) and gate 1a/1b/1c/2/2b/3/4/5/5b/6 pass at the old pin — Evidence row 5. **Not shown here:** that a configure takes the word — no image was built for this commit; T2's build is the first. `README.md` did not name the flag and is not edited. |
| 2 | T2: pin, patch re-fit, launchers, owner build, gate on the new image | `versions.env`, `patches/0001`, `run`, `run-hy4`, `run-ink`, `RULES.md`, `README.md` | blocked | **Waits on the owner's `./build` (2026-11-28).** The agent's half of steps 1–4 follows this commit and is not committed: `versions.env`, `patches/0001-buffered-io-switch.patch`, `run`, `run-hy4`, `run-ink` and `context/plans/RULES.md` are edited in the working tree, the preflight and gate steps 1–4 run on them, and they stay dirty together — gate steps 5, 5b and 6 fail until an image is labelled `111b050…`. Then step 6: the image, the build log, the full gate, both step 5 controls, `README.md`, the commit. Until the build, a restart needs the old image **and** the flag the dirty launchers no longer pass: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 ./run-ink` (one slot, nothing more needed), or for `./run`, the same with `EXTRA_ARGS=--slot-full-context`. |
| 3 | T3: owner boots, `./run-ink`, `./run`, `./run-hy4`, requests answered | tracker Evidence | pending | |
| 4 | T4: harvest and close | `context/` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-11-28 | project gate 1–6 with 5b, old pin `400b411`, image `iphands/basalt-blackwell:cu1343-sm120` (id `6ffa8feb7a69`, labels `ai.basalt.ref=400b411c…`, `ai.basalt.patches=0001-buffered-io-switch.patch:a3553ec6bb8c`), before the plan commit | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`; `env ok`; `shellcheck ok (product)`; `shellcheck ok (audit)`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 8 server: 164 engine flags known)`; `pack flags ok` ×4 (`./run`: `qwen4exp takes --max-context 362144 --kv int8 --ple-io ram --batch 3`; `./run --single`: the same without `--batch 3`; `./run-hy4`: `hy4flash takes --max-context 362144 --kv fp16`; `./run-ink`: `inkling2 takes --max-context 362144 --kv fp16`); `imports ok (46 serve modules)` | 1 | the baseline T1 and T2 are compared against. Run while the owner's `basalt` container served Inkling 2 Mini on the same image id |
| 2026-11-28 | `git ls-remote --tags --heads https://github.com/jesdga95/basalt.git`, filtered to `v0.5.6`, `v0.5.7`, `v0.6` and `main` | `refs/tags/v0.6.0` = `70c4f0f4…`, `refs/tags/v0.6.0^{}` = `111b050dac1f1ab2c561b57815cfb6791e0ab31f`; `main` = `76c3722c…` | 1 | verbatim in the plan § *Pre-Identified Bug/Issue* |
| 2026-11-28 | agent: `git -C vendor/basalt fetch --quiet origin`, then reads of the fetched objects with the checkout left at `400b411` (`OLD`; `NEW` = `111b050`): `rev-list --count` both ways, `merge-base`, `log -1`, `cat-file -p v0.6.0`, `ls-tree --name-only NEW:src/models`; `rev-parse OLD:<f>` against `NEW:<f>` for 25 files; `diff --no-renames --name-only OLD NEW` counted by directory, and `--name-status` under `serve`, `src/platform`, `cmake`, `data`, `src/ngram`, `docs/changelog`; `diff OLD NEW -- Dockerfile src/platform/direct_file.cpp serve/config.py tools/model_file.py docs/building.md src/models/hy4flash/adapter.cpp src/models/inkling2/adapter.cpp tests/models/qwen4exp/cli/kv_batch_test.cpp` and four reader files; `show NEW:docs/changelog/0.6.0.md`, `NEW:docs/running.md`, `NEW:docs/architecture/batching.md`, `NEW:cmake/models.cmake` (and `OLD:`), `NEW:serve/monitor.py`, `NEW:serve/handler.py`; `grep -n` in `NEW:serve/config.py`, `NEW:serve/engine/vision.py`, `NEW:CMakeLists.txt` | 289 ahead, 0 behind, merge base `400b411`; the `v0.6.0` tag object unsigned; seven model folders. Same blob at both pins: `.dockerignore`, `requirements.txt`, `LICENSE`, `include/basalt/platform/file.hpp`, `src/platform/file.cpp`, `src/core/loader.cpp`, `model_file.cpp`, `file_reads.cpp`, `src/models/qwen4exp/flags.cpp`. Changed: `Dockerfile` (one word), `src/platform/direct_file.cpp`, `cmake/models.cmake`, `tools/model_file.py`, `THIRD_PARTY_LICENSES`, `docs/building.md`, `serve/config.py`, `serve/engine/vision.py`, four reader files, three model files. 795 files changed. The rest is the plan's Key Facts table, row by row | 1 | after the fetch `git -C vendor/basalt status --porcelain --untracked-files=all` is empty and `HEAD` is still `400b411`. Reads of named files fetched those blobs on demand; every other probe ran under `GIT_NO_LAZY_FETCH=1` |
| 2026-11-28 | the patch against v0.6.0, in a scratch directory holding `NEW`'s copies of its three files: `patch -p1 --fuzz=0 --no-backup-if-mismatch --dry-run < patches/0001-buffered-io-switch.patch`; then the two unchanged sections applied, `direct_file.cpp` edited as the plan's T2 says, `diff -u` per file | `checking file include/basalt/platform/file.hpp`; `checking file src/platform/direct_file.cpp`; `Hunk #1 FAILED at 384.`; `Hunk #2 FAILED at 416.`; `2 out of 2 hunks FAILED`; `checking file src/platform/file.cpp`. The rehearsal: `patching file` ×2 for the unchanged sections, a 6-hunk diff, the `direct_file.cpp` hunk at `@@ -400,8 +400,8 @@` | 1 | a rehearsal on three files, not `git apply --check` on the tree and not a compile: both are T2 step 2 |
| 2026-11-28 | T1: `PREFLIGHT_ONLY=1 ./build` and the project gate 1–6 with 5b after the `Dockerfile` edit, pin `400b411`; `git -C vendor/basalt show 400b411:cmake/models.cmake \| grep -n BASALT_MODELS` | `Check complete, no warnings found.`; `preflight ok`; the gate's lines as in row 1 (`flags ok (3 engine, 8 server: 164 engine flags known)`, four `pack flags ok`, `imports ok (46 serve modules)`). `cmake/models.cmake:10` at the old pin: `set(BASALT_MODELS "all" CACHE STRING` | 1 | the gate lints the Dockerfile and builds nothing: steps 5–6 ran against the image built before this edit |

## Notes / Deviations

- **2026-11-28 — the first repin in this project that is not the pin alone.** Plans 08, 10, 13 and 15
  changed `versions.env` and `README.md`; this one needs a build flag, a re-fitted patch and a
  launcher change, found in the release notes' *Upgrading* section and the diff of the patch's files.
- **2026-11-28 — Plan 15 was caught up first** (commits `e5c80f7`, `a21e103`): its pin edit had sat
  uncommitted since 2026-11-25, and the Inkling session on the v0.5.7 image was recorded before a
  v0.6.0 boot replaces its container.
- **2026-11-28 — the agent fetched `origin` into `vendor/basalt` before the plan was written**, as in
  Plans 13 and 15: objects only, no checkout.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| **An API key for the server** | v0.6.0's request monitor serves each model's last 100 prompts and replies at `/api/monitor` to anyone the port answers when no key is set; the launchers set none by default | owner decision. Today: `API_KEY=… ./run-ink`. A default or a refusal is a launcher plan |
| Build only the served models (`-DBASALT_MODELS="qwen4exp;hy4flash;inkling2"`) | seven models are compiled and shipped, three are served; now a one-word edit in `Dockerfile` | owner decision |
| `--ple-io ram` in `./run-hy4` | the engine takes it for Hy4-flash from v0.6.0 (#841); it is what `./run` does for Flash-Next's table, and may make `./preload` unnecessary for the Engram table | owner decision; a launcher change with a boot from NFS to prove it — the boot Plans 11 and 12 still wait on |
| `PARALLEL` up to 64 and the KV pool in `./run-ink` | upstream's headline for Inkling 2 Mini; the launcher holds `PARALLEL` to 1..8 and has no pool knob | Plan 05 (tuning), if wanted |
| `KV=int8` in `./run-ink`; the MX8 Inkling pack | carried from Plan 15's Follow-ups | owner decision |
| Plans 13 T2/T3, 14 T5, 15 T2/T3 and the older open rows (08, 10, 11, 12) | each waits on a boot of an image a plain launcher no longer selects, or on a harvest | owner decision: boots with `IMAGE_OVERRIDE`, or `skipped` with the reason; the harvests are agent work |
| Re-target Plan 09 (audit) to `111b050` plus `patches/` | stale since Plan 10 T1; v0.6.0 adds a store of request text and about 30 hardening pull requests worth reading | owner decision; `SERIES.md` row 09 |
