# Plan 40 — Hy4.1-flash launcher: `./run-hy4.1-flash`

> **Status**: in-progress
> **Created**: 2026-12-28
> **Revised**: 2026-12-28 — T4 added: `KV=fp8` and `VRAM_RESERVE_MIB=2560` by default, after the first boot refused a picture
> **Depends on**: Plan 39 T1 (the first image with the model); Plans 11 and 17 (abandoned: the Hy4-flash launcher and its Engram table in RAM); Plan 32 (the launcher this copies)
> **Goal**: `./run-hy4.1-flash` serves `Hy4.1-flash-NVFP4.basalt` on `:8700` with the engine's own flags for it, checked by the gate.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: a launcher for Tencent's Hy4.1-flash, whose pack the owner is downloading.

**Deliverables**:
1. `run-hy4.1-flash`; the other launchers name it for an `hy4flash` pack; gate steps 1, 2, 4, 5 and 5b; `README.md`, `AGENTS.md`.
2. An owner boot, with a real prompt of agent size.
3. Harvest.

**Estimated effort**: Small (one agent session, then the owner's boot).

---

## Scope

**In**: the above. **Out**: tuning; the community STQ packs; a second card; llama-proxy and Opencode settings (the alias stays `cosmo-6000`).
If the work must cross this line, stop and record a blocker.

---

## Context

The owner (2026-12-28): "I want a run script for this https://huggingface.co/jesdga/Hy4.1-flash-Basalt".

### Pre-Identified Bug/Issue

Today every launcher refuses the pack's architecture:

```text
  no launcher here serves it: ./run-hy4-flash was removed (Plan 38).
```

### Why a new file, on `./run-mistral5-nano`'s shape

The newest launchers check a pack's declared length and set sampling and effort; `./run-hy4-flash` did neither. *Rejected*: restoring that file.
It takes Hy4-flash packs too: the architecture and the flags are the same.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| Pack | 158,758,767,345 bytes; experts 77.84 GiB, `engram` 59.01, `gguf` and `dense` 8.4, `dfly` 1.59, vision 0.97; `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/` | the pack's own header, read 2026-12-28 during the download |
| Engine | v0.12.0 is the first release with the model | the model card; `docs/changelog/0.12.0.md` |
| KV formats | `fp16` (default), `fp8`; `int8`, `nvfp4` experimental; 14.6, 8.6, 9.2, 5.8 KB a position | `src/models/hy4flash/adapter.cpp`; `docs/models/hy4-flash.md` § *Memory* |
| Slots, context | up to 64; 1024..1048576, default 8192; the KV pool holds one whole context and takes its room from the expert tier as it grows | `model.hpp` `kBatchRows`; `context_policy.hpp`; the guide |
| Effort, sampling | the template takes `no_think` and `high`; temperature 0.9, top-p 1.0 | the pack's `chat_template.jinja`; Tencent's README and `generation_config.json` |
| Fit | Hy4-flash's pack of the same size: every expert on the card, 6395 MiB free, at 362144 `fp16`, nothing else on the card | `distilled.md` § *Hy4-flash on this card* (2026-11-20) |
| Engram from NFS | `--ple-io direct` stalled a 14,150-token prompt | `pitfalls.md` § *Hy4-flash from the NFS pack…* |
| The card today | `sd-server-6000` holds 15,658 MiB | `nvidia-smi`, 2026-12-28 |

---

## Step-by-Step Tasks

### T1: The launcher, the pointers, the gate

**File**: `run-hy4.1-flash`, the five other launchers that name packs, `context/plans/RULES.md`, `README.md`, `AGENTS.md`

**What to do**: defaults `MAX_CONTEXT=400000` (Opencode's limit), `KV=fp16`, `PLE_IO=ram`, `PARALLEL=4`, `EFFORT=high`, Tencent's sampling, `VISION=dynamic`.

**Verify**: `DRY_RUN=1 ./run-hy4.1-flash` on the real pack; the full gate 1–6 with 2c and 5b; its control `EXTRA_ARGS='--kv k8v4'` fails in 5b.

**Commit**: `[basalt][P40][T1][run] add ./run-hy4.1-flash for Hy4.1-flash on :8700`

### T2: Owner boot

**File**: the tracker's Evidence

**What to do**: the owner stops the running server and boots `./run-hy4.1-flash`; the agent reads the log.

**Verify**: the image is Plan 39's; a prompt of 10,000 tokens or more is read; tool calls parse; then the project gate.

**Expected observation**: `expert homes of 512 per layer` near 512 on the card without `sd-server-6000`, fewer with it; no `experts on SSD`
warning; prompts read in thousands of tok/s. Refuted by a stall, or experts left in the pack.

**Commit**: `[basalt][P40][T2][boot] record the owner's boot of Hy4.1-flash`

### T3: Harvest and close

**File**: `context/distilled.md`, `context/pitfalls.md`, `SERIES.md`

**What to do**: the boot's memory split and speeds; close by Rule C.

**Verify**: re-read each entry; then the project gate.

**Commit**: `[basalt][P40][close] Hy4.1-flash launcher: <outcome>`

---

### T4 (revision, owner request 2026-12-28): `KV=fp8` and a 2560 MiB reserve by default

**File**: `run-hy4.1-flash`, `README.md`, `context/plans/RULES.md` (step 4)

**Why**: the owner's first boot (every expert at home on the card, `fp16`, the engine's reserve of 512) refused a picture:

```text
basalt serve: the image could not be read: hy4flash: no device memory for the image encoder (1213 MiB)
```

`Session::encode_image` borrows the encoder's room from the expert tier, but `ExpertTier::lend_all` returns at once when `homes_.main > 0`
(`src/core/expert_tier_plan.cpp`) and no idle conversation leaves VRAM for a picture. The KV pool may grow until only the reserve is free.

**What to do**: a knob `VRAM_RESERVE_MIB` (default 2560) passed as `--vram-reserve-mib`; `KV` defaults to `fp8`. *Rejected*: `fp16` with the reserve
(about 275,000 tokens would fit, and the owner's conversations passed 311,000); `int8` (closer to `fp16` on short chunks, but experimental here,
added 2026-12-25, and with no long-context check).

**Verify**: `DRY_RUN=1 ./run-hy4.1-flash` shows both; `VRAM_RESERVE_MIB=2g` is refused; the full gate 1–6 with 2c and 5b.

**Expected observation** (the owner's next boot): `VRAM reserve: 2560 MiB`, `main card 512`, and a picture is read beside a conversation of
300,000 tokens or more. Refuted by experts in RAM, a refused prompt under 400000 tokens, or the same error.

**Commit**: `[basalt][P40][T4][run] ./run-hy4.1-flash: fp8 KV and a 2560 MiB VRAM reserve by default`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `run-hy4.1-flash` | new | P0 |
| `context/plans/RULES.md` | steps 1, 2, 4, 5, 5b | P0 |
| `README.md` | the launcher's section | P1 |

---

## Open Questions / Risks

1. **Risk: RAM.** The Engram table holds 59 GiB of 125; experts pushed off the card by the image server add about 15. If RAM runs short the engine
   leaves experts in the pack, on NFS: very slow. *How we'll settle it*: T2's start lines. *Mitigation*: stop the image server, or `KV=fp8`.
2. **Risk: a long conversation takes expert copies from the card.** By upstream's table 400000 `fp16` positions are 5.4 GiB, close to what was
   free on 2026-11-20. *How we'll settle it*: T2, with a long prompt.
3. **Risk: the reserve's figures are estimates** (T4): the largest picture's room, and the KV room left beside 2560 MiB (about 4.0 GiB against the
   3.4 GiB a 400000-token `fp8` conversation should take). *How we'll settle it*: the next boot's log.

---

## Verification Checklist

- [ ] T1: `DRY_RUN=1 ./run-hy4.1-flash` passes on the real pack, the other launchers name it, gate 1–6 with 2c and 5b pass, the control fails
- [ ] T2: a boot serves a prompt of 10,000 tokens or more and parses tool calls
- [ ] T4: the dry run shows `--kv fp8` and `--vram-reserve-mib 2560`, the gate passes; on a boot, a picture is read beside a conversation of 300,000 tokens
- [ ] T3: each harvested fact is in the file the tracker names, re-read after writing (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
