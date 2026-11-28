# Plan 18 — Inkling 2 Mini on v0.6.0: refuse a pack its decode cannot run, then serve the MX8 pack — Tracker

## Overview

- Status: 0% complete (0/3 tasks)
- Start date: 2026-11-28
- Plan: `context/plans/18_inkling_mx8_pack.md`
- Evidence: the table below. Test environment: host `cosmo`, RTX PRO 6000 (GPU 0), the packs on NFS
  (`/mnt/noir/scratch/ai/llm/models/vllm/jesdga/`).

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `18_inkling_mx8_pack.md`.
2. Environment: docker as yourself; `shellcheck` 0.11.0; `/mnt/noir` mounted; the gate's scratch
   paths pointed at a directory that exists.
3. Ordering: T1 → T2 → T3. **T2 waits on the owner's download** — an agent never downloads a pack —
   and then on the owner's boot; mark it `blocked` with the reason while it waits. The pack is whole
   when it is under its own name and its size equals its header's `file_bytes` (Plan 14).
4. Commit per task as `[basalt][P18][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `./run-ink` refuses a pack whose experts the pinned engine cannot decode | `lib/common.sh`, `run-ink`, `RULES.md`, `README.md` | pending | |
| 2 | T2: the MX8 pack — download, default, boot | `run-ink`, `RULES.md`, `README.md`, tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-11-28 | the failure and its cause: Plan 16 tracker, Evidence row 12 (the owner's paste, the engine log, the source at `111b050`, the pack's `experts.layout`) | every request `end=error` with `inkling2 experts_gate_up: the experts' formats or shape`; the decode kernel takes formats 40 and 46; the pack's layers 20–23 are format 8 | 1 | not repeated here; that row is the record |
| 2026-11-28 | `huggingface.co/api/models/jesdga/Inkling-2-Mini-Basalt/tree/main` and the model card, read through a fetch tool | one `.basalt` file listed: `Inkling-2-Mini-NVFP4-MX8.basalt`, `size` 19606374189, `lfs.oid` `28ec70723feaa037942a02f55b9d5e898276f3e62a3b1fa083745f932a041b99`; the card's table row gives "19.6 GB" and "0.5.6+", and its Run section `hf download jesdga/Inkling-2-Mini-Basalt Inkling-2-Mini-NVFP4-MX8.basalt --local-dir models` | 1 | `[CARD]`: a tool's report of the JSON and the page, not their bytes. The hash is also in `vendor/basalt/docs/models/inkling2.md:7-8` at the pin. The pack in use (`…-q8.basalt`) is not in the listing any more |
| 2026-11-28 | project gate 1–6 with 5b before the plan commit, pin `111b050`, image `44f63f015ff8` | `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`; `env ok`; both `shellcheck ok`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 7 server: 166 engine flags known)`; four `pack flags ok` (`./run-ink`: `inkling2 takes --max-context 362144 --kv fp16`, on the pack that then fails every request); `imports ok (52 serve modules)` | 1 | the baseline: green on a pack the engine cannot decode, which is what this plan adds a check for |

## Notes / Deviations

- **2026-11-28 — the plan starts from a pasted failure, not a request in words.** The owner pasted
  the server's crash loop; the agent diagnosed it, recorded it under Plan 16 T3, gave the rollback
  command, and opened this plan for the launcher check and the new pack.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Tell upstream? | their guide says the Q8_0 pack "loads" on a release whose decode refuses it, and the error names neither the pack nor the fix | the owner's call; not an agent's to file |
| The old pack on noir | 19.7 GB that only images before v0.6.0 serve | owner decision at T2 |
