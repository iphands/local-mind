# Plan 17 — Hy4-flash holds its Engram table in RAM: `--ple-io ram` in `./run-hy4` — Tracker

## Overview

- Status: 33% complete (1/3 tasks)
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
| 1 | T1: `PLE_IO` in `./run-hy4`, the gate, the README | `run-hy4`, `RULES.md`, `README.md` | done | `PLE_IO` (default `ram`; `ram` \| `direct`, anything else refused). `ram` puts `--ple-io ram` after `--kv`; `direct` passes no flag. The `== mode:` line names it, and the note the launcher prints is now two: for `ram`, that the table is read once at start; for `direct` on NFS, the old stall warning. `RULES.md` step 4: the default must carry `--kv fp16 --ple-io ram`, `PLE_IO=direct` must carry no `--ple-io`, `PLE_IO=disk` must be refused; step 5b's control prose says which launcher still refuses the flag. Gate 1a/1b/1c/2/2b/3/4/5/5b/6 pass on the v0.6.0 image; 5b prints the line the plan predicted; four controls fire — Evidence row 2. `README.md`: the knob row, § *Prerequisites*, the Status sentence, and what `./preload` is still for. **A parser check, not a boot**: that the table locks in RAM and a long prompt is answered is T2. |
| 2 | T2: owner boot from NFS, no `./preload`, a long prompt | tracker Evidence | blocked | **Waits on the owner (2026-11-28).** `docker stop basalt` if one is up, `./run-hy4`, then a request of 14,150 tokens or more as `cosmo-6000`. Nothing has booted on the v0.6.0 image at all yet (Plan 16 T3), so this would also be Hy4-flash's first boot since v0.5.0. |
| 3 | T3: harvest and close | `README.md`, `context/` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-11-28 | before the plan commit, pin `111b050`, image `44f63f015ff8`: project gate 1–6 with 5b; step 5b with `EXTRA_ARGS='--ple-io ram'` and with `EXTRA_ARGS='--ple-io disk'`; the Hy4-flash pack's section table read with python `struct` | gate: `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`, `env ok`, both `shellcheck ok`, `preflight ok`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, `flags ok (3 engine, 7 server: 166 engine flags known)`, four `pack flags ok` (`./run-hy4`: `hy4flash takes --max-context 362144 --kv fp16`), `imports ok (52 serve modules)`. With `--ple-io ram`: `pack flags ok (./run-hy4: hy4flash takes --max-context 362144 --kv fp16 --ple-io ram)`; `FAIL(pack-flags) ./run-ink: unknown argument: --ple-io`; both `./run` lines ok. With `--ple-io disk`: `FAIL(pack-flags) ./run-hy4: --ple-io disk: direct (the default) or ram`. Section `engram`: offset 92,641,689,600, 63,360,615,936 bytes (59.01 GiB) of a 158,746,168,309-byte pack | 1 | on every older image the first control read `FAIL(pack-flags) ./run-hy4: unknown argument: --ple-io` (`RULES.md` step 5b's prose). A parser check: nothing was loaded |
| 2026-11-28 | T1: `shellcheck -x run-hy4`; `DRY_RUN=1 ./run-hy4`, with `PLE_IO=direct`, with `PLE_IO=disk`; project gate 1–6 with 5b on image `44f63f015ff8`; step 4 with `PLE_IO=direct` in the environment; step 5b with `EXTRA_ARGS='--ple-io disk'` and with `PLE_IO=direct`; the step 5b snippet by hand against the **v0.5.7** image (`cu1343-sm120-400b411`) for both values | lint: no output. Default: `== mode:  1 slot × 362144, kv=fp16, ple-io=ram, vision=dynamic, io=buffered, …`, words `--kv fp16 --ple-io ram --parallel 1`. `PLE_IO=direct`: no `--ple-io` in the output, the NFS warning printed. `PLE_IO=disk`: `## PLE_IO must be ram or direct, got 'disk'.`, exit 1. Gate: `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`, `env ok`, both `shellcheck ok`, `preflight ok`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, `flags ok (3 engine, 7 server: 166 engine flags known)`, **`pack flags ok (./run-hy4: hy4flash takes --max-context 362144 --kv fp16 --ple-io ram)`** and the other three lines as before, `imports ok (52 serve modules)`. Controls: step 4 → `FAIL(dry:hy4) missing: --kv fp16 --ple-io ram` (and `./run`'s two, which read the same variable); 5b → `FAIL(pack-flags) ./run-hy4: --ple-io disk: direct (the default) or ram`; 5b with `PLE_IO=direct` → `pack flags ok (./run-hy4: hy4flash takes --max-context 362144 --kv fp16)`. On the v0.5.7 image: `PLE_IO=ram` → `FAIL(pack-flags) …: unknown argument: --ple-io`; `PLE_IO=direct` → `pack flags ok (…: hy4flash takes --max-context 362144 --kv fp16)` | 1 | the last pair is why `direct` passes nothing: it is the rollback form. Step 5's flag count did not move (`--ple-io` was already one of `./run`'s three engine flags). No server was up |

## Notes / Deviations

- **2026-11-28 — the plan was written while the owner's v0.6.0 build ran** and Plan 16 T2's files
  were still uncommitted; `run-hy4` and `RULES.md` are in both plans. This plan's edits to them
  were made only after Plan 16 T2 was committed, so the two tasks are two commits.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Plan 11 T3 and Plan 12 T4 wait on the same boot as T2 | a Hy4-flash boot from NFS with a long prompt answered is what each still needs | a pointer in each tracker at T2; closing them is their own harvest |
| `PARALLEL` above 1 for Hy4-flash | v0.6.0 batches up to 8 slots; "unproven" here | Plan 05 (tuning), if wanted |
