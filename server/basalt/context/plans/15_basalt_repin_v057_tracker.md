# Plan 15 — Repin Basalt to v0.5.7 and rebuild the image — Tracker

## Overview

- Status: 33% complete (1/3 tasks)
- Start date: 2026-11-25
- Plan: `context/plans/15_basalt_repin_v057.md`
- Evidence: the table below; build logs in `captures/build_<date>_<sha7>.log` (gitignored); boots
  read by the agent from the owner's running container. Test environment: host `cosmo`, RTX PRO 6000
  (GPU 0), the packs on NFS (`/mnt/noir/scratch/ai/llm/models/vllm/jesdga/`).

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `15_basalt_repin_v057.md`.
2. Environment: docker as yourself (no `sudo`); `shellcheck` 0.11.0 on `PATH`; `/mnt/noir` mounted.
   The gate's scratch files default to `/tmp/opencode/`, which does not exist in every shell — create
   it or point the two paths at a directory that does. Check `id -nG` lists `docker` before claiming
   steps 3–6. `GIT_NO_LAZY_FETCH=1` on every probe of `vendor/basalt` (a `blob:none` clone).
3. Ordering: T1 → T2 → T3. **T1 commits nothing until the owner's `./build` has produced the image**
   — gate steps 5, 5b and 6 fail with no image for `BASALT_SHA`. T1 step 3 and all of T2 are the
   owner's to run; mark the task `blocked` (with the reason) while it waits.
4. Commit per task as `[basalt][P15][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to `400b411`, preflight, owner build, gate on the new image | `versions.env`, `README.md` | done | `BASALT_SHA` is `400b411c58031d064812ea21a259b2381acdaa3e`; the owner's `./build` of 2026-11-25 made image `6ffa8feb7a69` (`cu1343-sm120-400b411`, labels `ai.basalt.ref` = the full SHA, `ai.basalt.patches=0001-buffered-io-switch.patch:a3553ec6bb8c`). The recipe needed **no change** and neither did the patch or the gate: `Dockerfile`, `Dockerfile.dockerignore`, `patches/0001` and the `RULES.md` snippets are untouched. The preflight says the patch fits, the build log shows it applied with no fuzz or offset, and the binary holds the string `BASALT_BUFFERED_IO`. Every `open_unbuffered` and `DirectFile` user is the same line at both pins (71 lines in 13 files). Gate 1a/1b/1c/2/2b/3/4/5/5b/6 pass on the new image; step 5's negative control fires — Evidence rows 4–9. `README.md` names the new pin and tag. **Recorded on 2026-11-28, three days after the build**: the owner built and booted without a word to the agent, so `versions.env` sat uncommitted until the next request (Notes). Boots are T2. |
| 2 | T2: owner boots, `./run-ink`, `./run`, `./run-hy4`, requests answered | tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-11-25 | project gate 1–6 with 5b, old pin `ff0b978`, image `iphands/basalt-blackwell:cu1343-sm120` (id `a3441f94bdf1`, labels `ai.basalt.ref=ff0b978d…`, `ai.basalt.patches=0001-buffered-io-switch.patch:a3553ec6bb8c`), before the plan commit | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`; `env ok`; `shellcheck ok (product)`; `shellcheck ok (audit)`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 8 server: 159 engine flags known)`; `pack flags ok` ×4 (`./run`: `qwen4exp takes --max-context 362144 --kv int8 --ple-io ram --batch 3`; `./run --single`: the same without `--batch 3`; `./run-hy4`: `hy4flash takes --max-context 362144 --kv fp16`; `./run-ink`: `inkling2 takes --max-context 362144 --kv fp16`); `imports ok (44 serve modules)` | 1 | the baseline T1 is compared against; gate scratch paths pointed at the session's scratch directory. Run while the owner's `basalt` container served Inkling 2 Mini (three days up, the same image id); the dry runs report a busy port and do not refuse |
| 2026-11-25 | `git ls-remote --tags --heads https://github.com/jesdga95/basalt.git`, filtered to `v0.5` and `main` | `refs/tags/v0.5.7` = `cea3989c…`, `refs/tags/v0.5.7^{}` = `400b411c58031d064812ea21a259b2381acdaa3e`; `refs/tags/v0.5.6^{}` = `1e205ae8…`; `main` = `f71a5875…` | 1 | verbatim in the plan § *Pre-Identified Bug/Issue* |
| 2026-11-25 | agent: `git -C vendor/basalt fetch --quiet origin`, then reads of the fetched objects with the checkout left at `ff0b978` (`OLD`; `NEW` = `400b411`): `rev-list --count` both ways and through `1e205ae`, `merge-base`, `log -1`, `tag -l 'v0.5*'`, `cat-file -p v0.5.7`; `rev-parse OLD:<f>` against `NEW:<f>` for 22 files (three differ: `CMakeLists.txt`, `serve/config.py`, `serve/engine/vision.py`); `diff --no-renames --name-only OLD NEW` counted by directory, and `--name-status` under `serve`, `src/platform`, `src/core`, `src/ngram`, `src/vision`, `src/models`, `data`, `tools`; `diff OLD NEW -- CMakeLists.txt serve/config.py serve/engine/vision.py src/models/qwen4exp/flags.cpp src/models/hy4flash/adapter.cpp`; `show NEW:docs/changelog/0.5.6.md`, `NEW:docs/changelog/0.5.7.md`, `NEW:docs/models/inkling2.md`; `grep -n` in `NEW:serve/config.py`, `NEW:serve/engine/vision.py`, `NEW:serve/totals.py`, `NEW:src/models/inkling2/adapter.cpp`, `NEW:CMakeLists.txt` | 251 ahead (134 to v0.5.6, 117 more), 0 behind, merge base `ff0b978`; `400b411… 2026-11-23 0.5.7: changelog and index row (…); the version is 0.5.7`; tags `v0.5.0`, `v0.5.5`, `v0.5.6`, `v0.5.7` in the clone, the `v0.5.7` object unsigned. Same blob at both pins: `Dockerfile`, `.dockerignore`, `requirements.txt`, `tools/model_file.py`, `LICENSE`, `THIRD_PARTY_LICENSES`, `cmake/models.cmake`, `docs/building.md`; the patch's three files; `src/core/loader.cpp`, `model_file.cpp`, `conversation_store.cpp`, `file_reads.cpp`, `expert_source.cpp`, `src/vision/mmproj.cpp`, `src/ngram/ple_reader.cpp`; `tests/models/qwen4exp/cli/kv_batch_test.cpp`. Nothing changed under `src/platform` or `data`. 516 files changed. The rest is the plan's Key Facts table, row by row | 1 | after the fetch `git -C vendor/basalt status --porcelain --untracked-files=all` is empty and `HEAD` is still `ff0b978`. Reads of named files fetched those blobs on demand; every other probe ran under `GIT_NO_LAZY_FETCH=1` |
| 2026-11-25 | T1 step 2, agent: `PREFLIGHT_ONLY=1 ./build` with `versions.env` at `400b411` | `== vendor/basalt at 400b411c58031d064812ea21a259b2381acdaa3e, clean`; `== patch fits: 0001-buffered-io-switch.patch`; both CUDA digests resolve; `Check complete, no warnings found.`; `preflight ok` | 1 | the build command it printed carries `--build-arg BASALT_PATCHES=0001-buffered-io-switch.patch:a3553ec6bb8c` |
| 2026-11-25 | T1 step 2, agent: `grep -rn 'open_unbuffered\|DirectFile' src include` in `vendor/basalt` at `ff0b978` (before the checkout moved) and at `400b411`, line numbers stripped, sorted, `diff`; `grep -rln` of the same for the file list; `grep -rn O_DIRECT src --include=*.cpp \| grep '::open'` at both; `grep -rn 'open_unbuffered\|DirectFile\|O_DIRECT\|bypasses_cache' src/model src/models/inkling2 src/program/serve` | 71 lines in 13 files at each pin, `diff` empty for the lines, the file list and the four `::open` lines (`src/platform/direct_file.cpp:387`, `src/platform/file.cpp:356`, `:362`, `:371`); nothing in the three new-code directories | 1 | the old-pin sweep is byte-identical to Plan 13's (`cmp`). `vendor/basalt` clean afterwards |
| 2026-11-25 | T1 step 2, agent: project gate on the dirty tree, new pin, before any image for it; `DRY_RUN=1 ./run-ink`; `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-ff0b978 DRY_RUN=1 ./run-ink` | steps 1, 2, 2b, 3 as in row 1; `dry-run ok (image: stub:none)`; `FAIL(flags) no image for BASALT_SHA — run ./build`; `FAIL(pack-flags) no image for BASALT_SHA — run ./build`; `FAIL(imports) no image for BASALT_SHA — run ./build`. The dry run ends `## no iphands/basalt-blackwell image is labelled ai.basalt.ref=400b411…; run ./build first.`; with the override it prints `== image: iphands/basalt-blackwell:cu1343-sm120-ff0b978` | 1 | the three FAILs are why nothing was committed then |
| 2026-11-25 | owner: `./build`; log `captures/build_2026-11-25_400b411.log` (622 lines), read by the agent on 2026-11-28 | `#14 … == applying 0001-buffered-io-switch.patch`, `patching file` ×3, no `fuzz`, `offset` or `Hunk` line; the cmake configure + build step is `#15 DONE 358.1s`, 461 ninja targets; image created 11:44:33 PST | 1 | v0.5.5: 327.9 s, 449 targets (Plan 13 tracker, Evidence row 7). `docker images` gives 3.5GB, as v0.5.5's |
| 2026-11-28 | `docker image inspect` on `iphands/basalt-blackwell:cu1343-sm120-400b411`; in it (`--network none`): `ls /opt/basalt/bin /opt/basalt/data/profiles`, `grep -c BASALT_BUFFERED_IO /opt/basalt/bin/basalt` | id `sha256:6ffa8feb7a69c64002b0c3343bd14af8b69dd43b4e03f32f6648b5ba0f28f245`; labels `ai.basalt.ref=400b411c58031d064812ea21a259b2381acdaa3e`, `ai.basalt.patches=0001-buffered-io-switch.patch:a3553ec6bb8c`, `ai.basalt.cuda=13.4.3`, `ai.basalt.arch=sm_120`; `bin` holds `basalt`, `basalt-bench`, `basalt-probe`, `basalt-vision`; the same five profiles as v0.5.5's image; the grep counts 2 | 1 | `cu1343-sm120` and `latest` list the same id `6ffa8feb7a69` |
| 2026-11-28 | project gate 1–6 with 5b, new pin, image `6ffa8feb7a69`; then step 5 with `EXTRA_ARGS=--no-such-flag` | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`; `env ok`; `shellcheck ok (product)`; `shellcheck ok (audit)`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 8 server: 164 engine flags known)`; `pack flags ok` ×4, the same four lines as row 1; `imports ok (46 serve modules)`. Control: `FAIL(flags) --no-such-flag` | 1 | v0.5.5 image: 159 engine flags known, 44 serve modules. `--gpu 0` passes the new parser. `image_for_pin` prints the moving tag, which lists the new id. Run while the owner's `basalt` container served Inkling 2 Mini on this image |

## Notes / Deviations

- **2026-11-25 — two releases in one repin.** The owner named 0.5.7; v0.5.6 was tagged the same day
  (2026-11-23) and is an ancestor of it. Both sets of release notes were read; no image is built
  for v0.5.6.
- **2026-11-25 — the agent fetched `origin` into `vendor/basalt` before the plan was written**, as in
  Plan 13: objects only, no checkout, no file in the tree changed. Gate step 3 makes the same fetch.
- **2026-11-25 — Plan 14 T4 was recorded first**, from the Inkling session that was still up
  (commit `5fe2fca`), because a boot on the new image replaces the container and its `docker logs`.

- **2026-11-28 — `versions.env` sat uncommitted for three days.** The handoff of 2026-11-25 asked the
  owner to say when the build was done; the image was built nine minutes after that commit and a server started
  on it eighty seconds later, and the next word to the agent was "repin to 0.6.0" on 2026-11-28. T1's
  steps 4–5 and T2's first boot were recorded then, before Plan 16 moved the pin again. Whether the
  image was published the agent did not check; locally the moving tags list the new image id.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `KV=int8` in `./run-ink` | the engine takes `--kv int8` for Inkling 2 Mini from v0.5.6 on (18 KiB a position against fp16's 32); the launcher refuses the value and gate step 4 asserts that refusal | owner decision; a small launcher change with its gate assertion and README row |
| The MX8 Inkling pack (`Inkling-2-Mini-NVFP4-MX8.basalt`, 19.6 GB, sha256 `28ec7072…1b99` in upstream's guide) | upstream's default from v0.5.6 on, "about 5% faster" on prompts; ours is the 0.5.5 pack. A download is the owner's; `./run-ink`'s default pack and the README's hash follow it | owner decision |
| `PARALLEL` above 1 for Inkling 2 Mini | v0.5.6 batches slots on every model ("Eight parallel slots at 4K keep every expert on the card"); Plan 14's follow-up said upstream had not measured it | Plan 05 (tuning), if wanted |
| Plan 13 T2's missing `./run-hy4` boot on the v0.5.5 image, and Plan 13 T3 | once the pin moves a plain `./run-hy4` boots v0.5.7; the v0.5.5 boot needs `IMAGE_OVERRIDE`, or the row a `skipped` with the reason | owner decision; Plan 13's tracker |
| Plan 14 T5 (harvest and close) | T4 is recorded; the harvest is agent work that needs a green gate, so it follows T1 here | Plan 14's tracker |
| Plan 12 T3 (record the patched build, gate step 6b); Plan 08 T3/T5, Plan 10 T2/T3, Plan 11 T3/T4, Plan 12 T4/T5 | carried from Plan 13's Follow-ups, unchanged | owner decision; each plan's tracker |
| Re-target Plan 09 (audit) to `400b411` plus `patches/` | stale since Plan 10 T1, three releases further now | owner decision; `SERIES.md` row 09 |
| `--api-key-file` in the launchers; building only the served models | carried from Plan 13's Follow-ups | a later plan each |
| Prometheus `/metrics`, persistent totals (`--totals-file`) | new server features at v0.5.7 that the launchers do not turn on; totals need a file path that survives the container | owner decision; a later plan if wanted |
