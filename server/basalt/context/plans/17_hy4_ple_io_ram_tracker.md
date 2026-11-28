# Plan 17 — Hy4-flash holds its Engram table in RAM: `--ple-io ram` in `./run-hy4` — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
- Start date: 2026-11-28
- Plan: `context/plans/17_hy4_ple_io_ram.md`
- Evidence: the table below; the boot read by the agent from the owner's running container. Test
  environment: host `cosmo`, RTX PRO 6000 (GPU 0), 125 GiB of RAM, the pack on NFS
  (`/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Hy4-flash-NVFP4.basalt`).

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `17_hy4_ple_io_ram.md`.
2. Environment: docker as yourself; `shellcheck` 0.11.0; `/mnt/noir` mounted; the gate's scratch
   paths pointed at a directory that exists.
3. Ordering: T1 → T2 → T3. **T1 needs the v0.6.0 image** (Plan 16 T2): on an older one gate step 5b
   fails, correctly, with `unknown argument: --ple-io`. T2 is the owner's boot; mark it `blocked`
   with the reason while it waits.
4. Commit per task as `[basalt][P17][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `PLE_IO` in `./run-hy4`, the gate, the README | `run-hy4`, `RULES.md`, `README.md` | pending | |
| 2 | T2: owner boot from NFS, no `./preload`, a long prompt | tracker Evidence | pending | |
| 3 | T3: harvest and close | `README.md`, `context/` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-11-28 | before the plan commit, pin `111b050`, image `44f63f015ff8`: project gate 1–6 with 5b; step 5b with `EXTRA_ARGS='--ple-io ram'` and with `EXTRA_ARGS='--ple-io disk'`; the Hy4-flash pack's section table read with python `struct` | gate: `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`, `env ok`, both `shellcheck ok`, `preflight ok`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, `flags ok (3 engine, 7 server: 166 engine flags known)`, four `pack flags ok` (`./run-hy4`: `hy4flash takes --max-context 362144 --kv fp16`), `imports ok (52 serve modules)`. With `--ple-io ram`: `pack flags ok (./run-hy4: hy4flash takes --max-context 362144 --kv fp16 --ple-io ram)`; `FAIL(pack-flags) ./run-ink: unknown argument: --ple-io`; both `./run` lines ok. With `--ple-io disk`: `FAIL(pack-flags) ./run-hy4: --ple-io disk: direct (the default) or ram`. Section `engram`: offset 92,641,689,600, 63,360,615,936 bytes (59.01 GiB) of a 158,746,168,309-byte pack | 1 | on every older image the first control read `FAIL(pack-flags) ./run-hy4: unknown argument: --ple-io` (`RULES.md` step 5b's prose). A parser check: nothing was loaded |

## Notes / Deviations

- **2026-11-28 — the plan was written while the owner's v0.6.0 build ran** and Plan 16 T2's files
  were still uncommitted; `run-hy4` and `RULES.md` are in both plans. This plan's edits to them
  were made only after Plan 16 T2 was committed, so the two tasks are two commits.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Plan 11 T3 and Plan 12 T4 wait on the same boot as T2 | a Hy4-flash boot from NFS with a long prompt answered is what each still needs | a pointer in each tracker at T2; closing them is their own harvest |
| `PARALLEL` above 1 for Hy4-flash | v0.6.0 batches up to 8 slots; "unproven" here | Plan 05 (tuning), if wanted |
