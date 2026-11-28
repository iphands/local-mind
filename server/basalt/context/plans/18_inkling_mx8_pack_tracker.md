# Plan 18 — Inkling 2 Mini on v0.6.0: refuse a pack its decode cannot run, then serve the MX8 pack — Tracker

## Overview

- Status: 33% complete (1/3 tasks)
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
| 1 | T1: `./run-ink` refuses a pack whose experts the pinned engine cannot decode | `lib/common.sh`, `run-ink`, `RULES.md`, `README.md` | done | `pack_expert_types` in `lib/common.sh` prints the format numbers in a pack's `experts.layout` (`8` and `40` for the pack in use; `40` for the Flash-Next and Hy4-flash packs, which `./run-ink` never reaches). `run-ink`, after the architecture check: a format other than 40 or 46 with no `IMAGE_OVERRIDE` is refused, with the `hf download` line for the MX8 pack and the rollback command; a dry run prints one `a real run would refuse` line and goes on; with `IMAGE_OVERRIDE` set it is a note. `RULES.md` step 4: `mkpack` takes an optional layout, and five assertions cover the note, the dry-run report, a native-format pack and a pack with no layout. The real refusal was shown with a stub `docker` first on `PATH` — Evidence row 4. Gate 1a/1b/1c/2/2b/3/4/5/5b/6 pass. **The default `./run-ink` now refuses** — the default pack is still the old one; T2 changes that. |
| 2 | T2: the MX8 pack — download, default, boot | `run-ink`, `RULES.md`, `README.md`, tracker Evidence | blocked | **Waits on the owner's download (2026-11-28).** On noir, where the packs are kept: `hf download jesdga/Inkling-2-Mini-Basalt Inkling-2-Mini-NVFP4-MX8.basalt --local-dir .` (19,606,374,189 bytes, sha256 `28ec7072…1b99`). Until then Inkling is served by `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 ./run-ink`. |
| 3 | T3: harvest and close | `context/` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-11-28 | the failure and its cause: Plan 16 tracker, Evidence row 12 (the owner's paste, the engine log, the source at `111b050`, the pack's `experts.layout`) | every request `end=error` with `inkling2 experts_gate_up: the experts' formats or shape`; the decode kernel takes formats 40 and 46; the pack's layers 20–23 are format 8 | 1 | not repeated here; that row is the record |
| 2026-11-28 | `huggingface.co/api/models/jesdga/Inkling-2-Mini-Basalt/tree/main` and the model card, read through a fetch tool | one `.basalt` file listed: `Inkling-2-Mini-NVFP4-MX8.basalt`, `size` 19606374189, `lfs.oid` `28ec70723feaa037942a02f55b9d5e898276f3e62a3b1fa083745f932a041b99`; the card's table row gives "19.6 GB" and "0.5.6+", and its Run section `hf download jesdga/Inkling-2-Mini-Basalt Inkling-2-Mini-NVFP4-MX8.basalt --local-dir models` | 1 | `[CARD]`: a tool's report of the JSON and the page, not their bytes. The hash is also in `vendor/basalt/docs/models/inkling2.md:7-8` at the pin. The pack in use (`…-q8.basalt`) is not in the listing any more |
| 2026-11-28 | project gate 1–6 with 5b before the plan commit, pin `111b050`, image `44f63f015ff8` | `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`; `env ok`; both `shellcheck ok`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 7 server: 166 engine flags known)`; four `pack flags ok` (`./run-ink`: `inkling2 takes --max-context 362144 --kv fp16`, on the pack that then fails every request); `imports ok (52 serve modules)` | 1 | the baseline: green on a pack the engine cannot decode, which is what this plan adds a check for |
| 2026-11-28 | T1: `shellcheck -x run-ink lib/common.sh`; `pack_expert_types` on the three real packs; `DRY_RUN=1 ./run-ink`; `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 DRY_RUN=1 ./run-ink`; **a real `./run-ink`** with a stub `docker` (a script that logs its arguments and exits 0) first on `PATH` and no `IMAGE_OVERRIDE`; project gate 1–6 with 5b; step 5b alone (no `IMAGE_OVERRIDE` in its environment) | lint: no output. Types: `8 40` (the Inkling pack in use), `40` (Hy4-flash), `40` (Flash-Next). Dry run: `== (DRY_RUN) a real run would refuse: this pack's experts include format 8, which the pinned engine cannot decode (it takes 40 = NVFP4 and 46 = MXFP8)`, then `== (DRY_RUN) nothing started`, exit 0. With the override: `== image: …-400b411`, `== note:  this pack's experts include format 8, which Basalt 0.6.0 and later cannot decode (it would load, then fail every request). IMAGE_OVERRIDE is set: an image older than 0.6.0 is assumed.`, exit 0. Real run: `## …/Inkling-2-Mini-NVFP4-q8.basalt: this pack's experts include format 8, which the pinned engine cannot decode.` and six more lines (the type numbers, the `hf download` line, the rollback command), exit 1; the stub logged one call, `docker version`, and no `run`. Gate: `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`, `env ok`, both `shellcheck ok`, `preflight ok`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, `flags ok (3 engine, 7 server: 166 engine flags known)`, four `pack flags ok`, `imports ok (52 serve modules)`; 5b alone still prints `pack flags ok (./run-ink: inkling2 takes --max-context 362144 --kv fp16)` | 1 | the gate's step 4 exports `IMAGE_OVERRIDE`, so its default `./run-ink` dry run sees the note, and its assertion for the report sets `IMAGE_OVERRIDE=''`. No assertion was run against a launcher without the check; the check's two outcomes on the real pack above are the control. No server was up and none was started |

## Notes / Deviations

- **2026-11-28 — the plan starts from a pasted failure, not a request in words.** The owner pasted
  the server's crash loop; the agent diagnosed it, recorded it under Plan 16 T3, gave the rollback
  command, and opened this plan for the launcher check and the new pack.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Tell upstream? | their guide says the Q8_0 pack "loads" on a release whose decode refuses it, and the error names neither the pack nor the fix | the owner's call; not an agent's to file |
| The old pack on noir | 19.7 GB that only images before v0.6.0 serve | owner decision at T2 |
