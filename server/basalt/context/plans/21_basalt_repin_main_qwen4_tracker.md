# Plan 21 — Repin Basalt to `main` at `fb5945a` (Qwen4-35B-A3B) and rebuild the image — Tracker

## Overview

- Status: 0% complete (0/4 tasks)
- Start date: — (set when T1 starts)
- Plan: `context/plans/21_basalt_repin_main_qwen4.md`
- Evidence: the table below; build logs in `captures/` (gitignored). Test environment: host `cosmo`,
  RTX PRO 6000 (GPU 0), packs on NFS.

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `21_basalt_repin_main_qwen4.md`.
2. Environment: docker as yourself; `shellcheck` 0.11.0; `/mnt/noir` mounted; the gate's scratch
   paths pointed at a directory that exists.
3. Ordering: T1 → T2 → T3 → T4. **T2's `versions.env` edit stays uncommitted until the owner's
   `./build` has made the image**: gate steps 5, 5b and 6 need one.
4. Commit per task as `[basalt][P21][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: the slot flag follows the image | `lib/common.sh`, `run`, `run-hy4`, `run-ink`, `RULES.md`, `README.md` | pending | |
| 2 | T2: repin to `fb5945a`, preflight, owner build, gate on the new image | `versions.env`, `README.md` | pending | |
| 3 | T3: owner boots, the Qwen4 pack first | tracker Evidence | pending | |
| 4 | T4: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-04 | project gate 1–6 with 5b before the plan commit, pin `9085245`, the v0.6.2 image | `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`; `env ok`; both `shellcheck ok`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 7 server: 177 engine flags known)`; four `pack flags ok`; `imports ok (53 serve modules)`; no `FAIL` | 1 | the baseline |

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Move the pin to v0.7.0 once it is tagged | this pin is an unreleased commit | its own plan |
