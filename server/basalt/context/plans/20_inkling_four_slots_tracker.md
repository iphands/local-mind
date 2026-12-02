# Plan 20 — Inkling 2 Mini serves four slots by default: `PARALLEL=4` in `./run-ink` — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
- Start date: 2026-12-02
- Plan: `context/plans/20_inkling_four_slots.md`
- Evidence: the table below; the boot read by the agent from the owner's running container. Test
  environment: host `cosmo`, RTX PRO 6000 (GPU 0), 125 GiB of RAM, the MX8 pack on NFS
  (`/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Inkling-2-Mini-NVFP4-MX8.basalt`), image
  `cu1343-sm120-9085245` (v0.6.2).

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `20_inkling_four_slots.md`.
2. Environment: docker as yourself; `shellcheck` 0.11.0; `/mnt/noir` mounted; the gate's scratch
   paths pointed at a directory that exists; the v0.6.2 image on disk.
3. Ordering: T1 → T2 → T3. T2 is the owner's boot; mark it `blocked` with the reason while it waits.
4. Commit per task as `[basalt][P20][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `PARALLEL=4` in `./run-ink`, the gate, the README | `run-ink`, `RULES.md`, `README.md` | pending | |
| 2 | T2: owner boot with four slots | tracker Evidence | pending | |
| 3 | T3: harvest and close | `README.md`, `context/` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-02 | before the plan commit, pin `9085245`, image `a7e9664fad81`: `PARALLEL=4 DRY_RUN=1 ./run-ink`; `PARALLEL=8` and `PARALLEL=9`, `PARALLEL=64` the same; gate step 5b's snippet by hand for `./run-ink` with `PARALLEL=4`, printing the parsed `parallel` and `kv_pool`; project gate 1–6 with 5b; in `vendor/basalt` at the pin, `src/models/inkling2/model.cpp` (the pool sizing and its log line), `plan_charge.hpp`, `include/basalt/model/batch_driver.hpp` (`kGraphs`), `docs/models/inkling2.md` § *Parallel slots*, `docs/changelog/0.6.0.md` and `0.6.1.md` | dry run: `== mode:  4 slots × up to 362144 (one KV pool), kv=fp16, vision=dynamic, io=buffered, …`, words `--parallel 4`. `PARALLEL=8`: a `docker run` line; `9` and `64`: `## PARALLEL must be 1..8, got '9'.` / `'64'`. By hand: `parallel = 4 kv_pool = True`, `inkling2 --max-context 362144 --kv fp16 --batch 4`, no error or warning in the model plan. Gate: `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`, `env ok`, both `shellcheck ok`, `preflight ok`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, `flags ok (3 engine, 7 server: 177 engine flags known)`, four `pack flags ok` (`./run-ink`: `inkling2 takes --max-context 362144 --kv fp16`), `imports ok (53 serve modules)`. Source: `kBatchGraphBytes = 3 * kMiB`, `kGraphs = 128` (charged above one slot), batch rows `min(320, 16 × slots)` of a 128 MiB slab; the pool's least is `max(one slot at the whole context, every slot at one granule)` | 1 | the server sends `--parallel` to the engine as `--batch`, so at one slot nothing is printed for it. The estimate in the plan (pool about 67,100 MiB; four slots at the whole context about 51,000 MiB) is arithmetic on the one-slot boot's figures, not a measurement. The owner's one-slot server was up; nothing was sent to it |

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| How many slots is best on this card | four is the owner's choice, not a measured winner; the engine takes up to 64 and decodes up to 8 rows a pass | Plan 05 (tuning), if wanted |
