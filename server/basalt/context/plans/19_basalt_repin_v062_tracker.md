# Plan 19 — Repin Basalt to v0.6.2 and rebuild the image — Tracker

## Overview

- Status: 0% complete (0/4 tasks)
- Start date: 2026-12-02
- Plan: `context/plans/19_basalt_repin_v062.md`
- Evidence: the table below; build logs in `captures/build_<date>_<sha7>.log` (gitignored); boots
  read by the agent from the owner's running container. Test environment: host `cosmo`, RTX PRO 6000
  (GPU 0), 125 GiB of RAM, the packs on NFS (`/mnt/noir/scratch/ai/llm/models/vllm/jesdga/`).

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `19_basalt_repin_v062.md`.
2. Environment: docker as yourself; `shellcheck` 0.11.0; `/mnt/noir` mounted; the gate's scratch
   paths pointed at a directory that exists; `vendor/basalt` holds the objects of `v0.6.2` (fetched
   2026-12-02) and is checked out by `PREFLIGHT_ONLY=1 ./build`, never by hand.
3. Ordering: T1 → T2 → T3 → T4. T1 is gated on the v0.6.0 image, before the pin moves. **T2's
   `versions.env` edit stays uncommitted until the owner's `./build` has made the image** — gate
   steps 5, 5b and 6 need one — and T2 is `blocked` with that reason while it waits. T3 is the
   owner's boots.
4. Commit per task as `[basalt][P19][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `./run-ink`'s format check says what is true at both pins | `run-ink`, `README.md`, `context/distilled.md` | pending | |
| 2 | T2: repin to `9085245`, preflight, owner build, gate on the new image | `versions.env`, `README.md` | pending | |
| 3 | T3: owner boots, `./run-ink`, `./run`, `./run-hy4`, requests answered | tracker Evidence | pending | |
| 4 | T4: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-02 | the state before the plan: `git status --short .`, `git log --oneline -1`, `docker images iphands/basalt-blackwell`, `docker ps`, `ls -lt captures`, `git ls-remote --tags https://github.com/jesdga95/basalt.git` | tree clean at `9533e7b`; `BASALT_SHA=111b050…`; newest image `44f63f015ff8` (`cu1343-sm120`, `cu1343-sm120-111b050`, `latest`), no image or build log for a later pin; container `basalt` up 3 days on it (`./run-ink`, the MX8 pack — recorded as Plan 16 tracker, Evidence row 13, commit `96a257e`); tags `v0.6.1^{}` = `5d7ebe38…`, `v0.6.2^{}` = `9085245e…` | 1 | nothing had been built or booted past v0.6.0 without a record, unlike 2026-11-28 |
| 2026-12-02 | the pre-read, after `git -C vendor/basalt fetch origin` (checkout left at `111b050`, `git status --short` empty): `git rev-list --count`, `git diff --no-renames --name-status 111b050 9085245`, `git rev-parse <pin>:<file>` for the patch's three files, `git show 9085245:<file>` for the two changelogs, `cmake/models.cmake`, `src/models/inkling2/{session.cpp,kernels/experts.cu,adapter.cpp,dflash2.cpp}`, `src/models/hy4flash/model.cpp`, `serve/handler.py`; `git diff 111b050 9085245 -- CMakeLists.txt cmake/models.cmake serve/config.py` | 507 commits (505 + 2); 677 files (156 A, 3 D, 518 M); the patch's three files have the same blob ids at both pins; both *Upgrading* sections say no flag or config key is removed or renamed; `all` builds nine models (was seven); Inkling's decode sends a layer that is not 40 or 46 to `native_expert_grouped` instead of throwing; `--ple-io` still `direct` or `ram` for Hy4-flash; new routes `/sleep`, `/wake`, `/v1/completions` and three KoboldCpp ones — the plan's Key Facts table has each with its line | 1 | source and documents only: nothing was built or run. Blobs were fetched for the named files alone |
| 2026-12-02 | project gate 1–6 with 5b before the plan commit, pin `111b050`, image `44f63f015ff8` | `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`; `env ok`; both `shellcheck ok`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 7 server: 166 engine flags known)`; four `pack flags ok` (`./run`: `qwen4exp takes --max-context 362144 --kv int8 --ple-io ram --batch 3`; `./run --single`; `./run-hy4`: `hy4flash takes --max-context 362144 --kv fp16 --ple-io ram`; `./run-ink`: `inkling2 takes --max-context 362144 --kv fp16`); `imports ok (52 serve modules)` | 1 | the baseline the new image's lines are read against |

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Let `./run-ink` serve a Q8_0-layer pack on the pinned image | v0.6.1 on has a decode branch for it (#917); the launcher still refuses because nothing here has booted it. One boot with `IMAGE_OVERRIDE=<the v0.6.2 image> ./run-ink <the old pack>` settles it | owner decision; then a launcher change with its gate assertions |
| `KV=int8` and `KV=nvfp4` in `./run-ink`; `--kv k8v5` and `--kv nvfp4` in `./run` | the engine takes them at this pin; the launchers' accepted values are narrower | owner decision; Plan 05 (tuning), if wanted |
| An API key for the server | carried from Plan 16: the request monitor, and from v0.6.1 `/sleep` and `/wake`, answer anyone the port answers when no key is set | owner decision. Today: `API_KEY=… ./run-ink` |
| Build only the served models | carried from Plan 16; `all` is nine models now, three served | owner decision |
| Re-target Plan 09 (audit) to `9085245` plus `patches/` | stale since Plan 10 T1 | owner decision; `SERIES.md` row 09 |
