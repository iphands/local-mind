# Plan 31 — Repin Basalt to v0.9.0 (`e013a79`), re-fit `patches/0001` and `patches/0003`, and rebuild the image — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
- Start date: 2026-12-18
- Plan: `context/plans/31_basalt_repin_v090.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Test environment: host `cosmo` (Gentoo, g++ 16,
  CUDA 13.4 at `/opt/cuda`), RTX PRO 6000 (GPU 0), driver 620.85.02, packs on NFS and in `models.local/`.

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `31_basalt_repin_v090.md`.
2. Environment: docker as yourself (the agent's session is in the `docker` group); `shellcheck`; `python3` with `jinja2`;
   `/mnt/noir` mounted; the gate's `/tmp/opencode` scratch path pointed at a directory that exists.
3. Ordering: T1 → T2 → T3. **T1's edits (`versions.env`, both patches) stay uncommitted until the owner's `./build` has made
   the image.** First thing on resume: `git status --short .`, `docker images iphands/basalt-blackwell | grep e013a79`,
   `ls captures/ | grep e013a79`, `docker ps`, `pgrep -af 'docker build'` — the owner builds and boots without saying so.
4. **The owner's commands** (from the project root):
   ```bash
   ./build                    # ~10 min; its log: captures/build_<date>_e013a79.log
   docker stop basalt
   scripts/loader-test        # loader_test's card cases on the RTX PRO 6000; paste its last lines
   ./run-qwen4                # or the launcher wanted; then use it
   ```
5. Commit per task as `[basalt][P31][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.
6. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to `e013a79`, re-fit both patches, owner build, gate on the new image | `versions.env`, `patches/0001-buffered-io-switch.patch`, `patches/0003-load-in-file-order.patch`, `README.md` | in-progress | Agent half done and uncommitted: pin, both patches (`464ef2bdd98a`, `466a7bc5bb98`), preflight, `loader_test` host cases (Evidence). Waits for the owner's `./build`; then gate 5, 5b, 6, the controls, `README.md` |
| 2 | T2: owner boots on the new image; `loader_test`'s card cases | tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-18 | Before anything: `git status --short .`, `docker images`, `docker ps`, `pgrep -af 'docker build'`; the open boot of Plan 29 read and recorded, the full gate at that commit | tree clean; container `basalt` on `cu1343-sm120-bb70ebe`; no build running; Plan 29 T3's boot committed at `5797f1f` with gate 1–6, 2c and 5b passing | 1 | the running boot went into Plan 29 before the pin moved |
| 2026-12-18 | `git fetch --tags origin` in `vendor/basalt`; both patches dry-run (`--fuzz=0`) on an export of `v0.9.0` | `0001`: `src/platform/file.cpp` hunk 1 `FAILED at 7`, the other five fit with offsets (318, 2, 38, 38). `0003`: `loader.cpp` fits with offsets 15–18; `loader_test.cpp` hunk 2 `FAILED at 748` | 1 | the plan's Pre-Identified section |
| 2026-12-18 | The re-fit: both patches applied to one export, the two rejected hunks fitted by hand (upstream's `<cstdlib>`; `file_order(f)` after upstream's `preallocated_staging(f)`), `diff -u` against a second export; the new patches applied to a third export, `cmp` against the first | `0001` `464ef2bdd98a…` (6 hunks; `+`/`-` lines the old patch's less `+#include <cstdlib>`), `0003` `466a7bc5bb98…` (12 hunks, `+`/`-` lines identical). Both apply with no offset or fuzz, exit 0; all five files identical | 1 each | |
| 2026-12-18 | With the pin and patches in the tree: `PREFLIGHT_ONLY=1 ./build`; `GPU=none scripts/loader-test` | `vendor/basalt at e013a79b3a598630784c716f058a0db1185e9f2e, clean`, `patch fits` ×2, `Check complete, no warnings found.`, `preflight ok`. `built: 0 warning lines`; `BASALT_LOAD_ORDER=file: each load reads its files once, in file order`; `loader_test: no CUDA device, the device cases are not run`; `loader_test: ok`; `== exit: 0` | 1 each | not run: the card cases (T2), the image build (T1, owner) |
| 2026-12-18 | The six dry runs' words through `v0.9.0`'s `serve.config.parse_settings` (host Python, on an export) | all six `OK`; `./run-qwen4`: `--max-context 400000 --kv int8 --ple-io ram --drafter mtp --max-running 6` | 1 | the server's parser on the host; not the binary (step 5b) |
| 2026-12-18 | Gate 0–6 with 2c and 5b on the tree with T1's edits | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=10 AUDIT_B=5 TOTAL_B=15`; `env ok`; both `shellcheck ok`; 2c at `HEAD` = `v0.9.0`: pinned and patched `calls=['write'] tag_in_content=False`, fence tests `OK`, `parser ok (HEAD, 2 patches: …)`; `preflight ok`; `dry-run ok (image: stub:none)`; `FAIL(flags)`, `FAIL(pack-flags)`, `FAIL(imports)`: `no image for BASALT_SHA — run ./build` | 1 | 5, 5b, 6 wait for the build |

## Notes / Deviations

- Gate step 2c already runs against v0.9.0's `serve/`: `vendor/basalt` is checked out at the new pin by the preflight.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `--conversation-idle-seconds` for the launchers | moves a conversation idle for S seconds out of VRAM so it stops holding the expert cache down; default 0 (never) | the owner's try with `EXTRA_ARGS`; a default is a plan |
