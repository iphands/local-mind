# Plan 26 — Repin Basalt to v0.7.1 (`7f065b4`) and rebuild the image — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
- Start date: 2026-12-07
- Plan: `context/plans/26_basalt_repin_v071.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Test environment: host `cosmo`,
  RTX PRO 6000 (GPU 0), packs on NFS and in `models.local/`.

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `26_basalt_repin_v071.md`.
2. Environment: docker as yourself (the agent's session was in the `docker` group on 2026-12-07: `id` lists
   `995(docker)`); `shellcheck`; `python3` with `jinja2` (gate step 2c); `/mnt/noir` mounted; the gate's
   scratch paths pointed at a directory that exists.
3. Ordering: T1 → T2 → T3. **T1's `versions.env` edit stays uncommitted until the owner's `./build` has made
   the image**: gate steps 5, 5b and 6 need one.
4. Commit per task as `[basalt][P26][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.
5. Rule P1: other writers are live here (Plan 25 is in progress in the same tree). Stage explicit paths;
   re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to `7f065b4`, owner build, gate on the new image | `versions.env`, `README.md` | in-progress | Agent half done 2026-12-07, uncommitted: `BASALT_SHA` and its comment moved; `PREFLIGHT_ONLY=1 ./build` → both patches fit, `preflight ok`, tag `cu1343-sm120-7f065b4` (Evidence row 1). **Next: the owner's `./build`.** |
| 2 | T2: owner boots on the new image | tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-07 | T1 agent half, before the build: `git fetch --tags origin` in `vendor/basalt`; `patch -p1 --fuzz=0 --dry-run` of both patches on an export of `v0.7.1`; gate step 2c with `GATE_2C_REV=v0.7.1`; a `git grep -F` of every launcher flag at both pins; `PREFLIGHT_ONLY=1 ./build` | `v0.7.1` → `7f065b4`, 133 commits on. `0001`: hunks 2–4 at offsets +1, +26, +26. `0003`: clean. `parser ok (v0.7.1, 2 patches: pinned call, patched call, fence tests OK)`. Flags: all present at both pins. `== vendor/basalt at 7f065b4…, clean`, `== patch fits:` for both, `Check complete, no warnings found.`, `preflight ok`, tag `cu1343-sm120-7f065b4` | 1 | the plan's Key Facts |

## Notes / Deviations

- None yet.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Re-download or re-splice the Qwen4 pack for 0.7.1's n-gram table | KLD 0.0721 → 0.0711; the 0.7.0 pack still runs at the same speed | the owner's call; no plan yet |
