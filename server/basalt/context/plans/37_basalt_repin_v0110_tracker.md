# Plan 37 — Repin Basalt to v0.11.0 (`14a54d7`) and rebuild the image — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
- Start date: 2026-12-22
- Plan: `context/plans/37_basalt_repin_v0110.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Test environment: host `cosmo` (Gentoo, CUDA 13.4 at
  `/opt/cuda`), RTX PRO 6000 (GPU 0).

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `37_basalt_repin_v0110.md`.
2. Environment: docker as yourself (the agent's session is in the `docker` group); `shellcheck`; `python3` with `jinja2`;
   the gate's `/tmp/opencode` scratch path pointed at a directory that exists.
3. Ordering: T1 → T2 → T3. **T1's edits (`versions.env`, `README.md`) stay uncommitted until the owner's `./build` has made the
   image.** First thing on resume: `git status --short .`, `docker images iphands/basalt-blackwell | grep 14a54d7`,
   `ls captures/ | grep 14a54d7`, `docker ps`, `pgrep -af 'docker build'` — the owner builds and boots without saying so.
4. **The owner's commands** (from the project root):
   ```bash
   ./build                    # its log: captures/build_<date>_14a54d7.log
   ./publish                  # if wanted
   docker stop basalt basalt-qwen4
   ./run-two                  # or the launcher wanted
   ```
5. Commit per task as `[basalt][P37][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.
6. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Open Unknowns

- None blocking.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to v0.11.0, owner build, gate on the new image | `versions.env`, `README.md` | in-progress | Agent half done and uncommitted (Evidence); waits on the owner's `./build` for gate 5, 5b and 6 |
| 2 | T2: owner boot on the new image | tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-22 | Both patches on a `git archive` export of `14a54d7`: `patch -p1 --fuzz=0 --dry-run`, then applied; `git diff` of the build inputs, flag table, `serve/config.py` and `loader.cpp` from `313e289`; `docs/changelog/0.11.0.md` read | both apply; `0001` clean, `0003` with offsets only (37–62 lines), no fuzz. The rest is the plan's Key Facts | 1 | patch hashes unchanged: `c5b322e36862`, `52c59f2526ea` |
| 2026-12-22 | With the pin in the tree: `PREFLIGHT_ONLY=1 ./build`; `GPU=none scripts/loader-test` | `Check complete, no warnings found.`, `preflight ok`; `0 warning lines`, `loader_test: no CUDA device, the device cases are not run`, `loader_test: ok`, `== exit:   0` | 1 | host cases only |
| 2026-12-22 | Gate 0–6 with 2c and 5b on the tree with T1's edits (bash blocks of RULES.md § *Project gate* extracted, `/tmp/opencode` pointed at the session scratch; the preflight first, the other blocks side by side) | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=13 AUDIT_B=5 TOTAL_B=18`; `env ok`; `shellcheck ok (product)`, `shellcheck ok (audit)`; `parser ok (HEAD, 2 patches: pinned call, patched call, fence tests OK)`; `preflight ok`; `dry-run ok (image: stub:none)`; 5, 5b, 6: `FAIL(…) no image for BASALT_SHA — run ./build` | 1 | 5/5b/6 fail for want of the owner's image, as expected |

## Notes / Deviations

- Plan 36 T3 (harvest and close) is still open; its boot evidence was recorded before this pin moved.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `scripts/loader-test`'s card cases | not run on the card since Plan 29's image | the owner's run with the GPU free |
