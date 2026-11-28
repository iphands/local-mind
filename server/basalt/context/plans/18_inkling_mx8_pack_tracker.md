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
| 2 | T2: the MX8 pack — download, default, boot | `run-ink`, `RULES.md`, `README.md`, tracker Evidence | blocked | **The pack and the default are done; waits on the owner's boot (2026-11-28).** The owner downloaded the pack on noir and pasted its `sha256sum`; the agent hashed it again through the NFS mount: both are the card's `28ec7072…1b99`, 19,606,374,189 bytes, equal to the header's `file_bytes`. Its `experts.layout`: layers 0–19 `40 40`, 20–23 `46 46` — Evidence row 5. `run-ink`'s default `PACK` is now that file; the refusal for an old-form pack now points at the default and prints the rollback with the pack named. `RULES.md` step 4: `ink-default` wants `serve /models/Inkling-2-Mini-NVFP4-MX8.basalt` and fails if the default dry run says `cannot decode`. `README.md`: Status, the rollback line, § *Prerequisites*, the knob row. Gate 1a/1b/1c/2/2b/3/4/5/5b/6 pass. **Not booted**: `docker stop basalt` if one is up, `./run-ink`, requests as `cosmo-6000`; the agent reads the logs. The old pack is still on noir (the owner's to keep or delete). |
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
| 2026-11-28 | T2, the pack: the owner's paste from noir (`hf download … --local-dir .` in `/home/iphands/models/vllm/jesdga`, 19.6G in 02:59, then `sha256sum`); agent on cosmo: `ls -l`, `sha256sum` of `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Inkling-2-Mini-NVFP4-MX8.basalt`, the header with python `struct`, `pack_sections`, `pack_expert_types`, the `experts.layout` section printed. Then the edits: `shellcheck -x run-ink lib/common.sh`; `DRY_RUN=1 ./run-ink`; project gate 1–6 with 5b on image `44f63f015ff8`; step 4 with `PACK=<the old pack>` in the environment; a real `./run-ink <the old pack>` with the stub `docker` first on `PATH`; `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 DRY_RUN=1 ./run-ink` with and without the old pack named | both hashes `28ec70723feaa037942a02f55b9d5e898276f3e62a3b1fa083745f932a041b99` (the card's); 19,606,374,189 bytes, header `BASALTMF` version 2, 10 sections, `file_bytes` equal to the size; sections `tokenizer/*` ×5, `experts` (15,670,484,992 bytes), `experts.layout` (799), `gguf`, `vision/mmproj`, `meta`; types `40 46`; layout header `# experts v6 … n_expert 128`, layers 0–19 `40 40` with 4,478,992-byte blobs, layers 20–23 `46 46` with 8,211,456-byte blobs. Lint: no output. Dry run: `== pack:  …/Inkling-2-Mini-NVFP4-MX8.basalt (19606374189 bytes, 18 GiB)`, no note and no report, `serve /models/Inkling-2-Mini-NVFP4-MX8.basalt`, exit 0. Gate: `PRODUCT_B=7 AUDIT_B=5 TOTAL_B=12`, `env ok`, both `shellcheck ok`, `preflight ok`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, `flags ok (3 engine, 7 server: 166 engine flags known)`, four `pack flags ok` (`./run-ink: inkling2 takes --max-context 362144 --kv fp16`, now read from the MX8 pack), `imports ok (52 serve modules)`. Control: `FAIL(dry:ink-default) missing: serve /models/Inkling-2-Mini-NVFP4-MX8.basalt` and `FAIL(dry:ink-default) the default pack is one the pinned engine cannot decode`. Real run on the old pack: the refusal, eight lines ending `IMAGE_OVERRIDE=…-400b411 ./run-ink <the old pack's path>`, exit 1; the stub logged `docker version` only. Override with the old pack: the `== note:` and exit 0; override alone: the MX8 pack, no note | 1 | the control is noisy: every launcher reads `PACK`, so the same run printed 60 other `FAIL` lines for `./run`, `./run-hy4` and `./preload`; the two above are the ones this task added or changed. **Nothing was booted**: that the v0.6.0 engine decodes this pack is the layout against the kernel's check, and the engine's parser taking the flags — not a request answered. That the v0.5.7 image serves the MX8 pack is the card's "0.5.6+", not tested here; the pair proven on that image is the old pack. No server was up |

## Notes / Deviations

- **2026-11-28 — the plan starts from a pasted failure, not a request in words.** The owner pasted
  the server's crash loop; the agent diagnosed it, recorded it under Plan 16 T3, gave the rollback
  command, and opened this plan for the launcher check and the new pack.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Tell upstream? | their guide says the Q8_0 pack "loads" on a release whose decode refuses it, and the error names neither the pack nor the fix | the owner's call; not an agent's to file |
| The old pack on noir | 19.7 GB that only images before v0.6.0 serve; no longer published, so a deleted copy cannot be fetched again | owner decision; asked 2026-11-28, kept until answered |
