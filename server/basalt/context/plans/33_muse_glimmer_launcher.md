# Plan 33 — Muse Glimmer 1.5 launcher: `./run-muse`

> **Status**: in-progress
> **Created**: 2026-12-19
> **Depends on**: Plan 31 T5 (the image `cu1343-sm120-ae6bfba`, v0.10.0, the first engine with `museglimmer`); Plan 32 (the launcher it is shaped after)
> **Goal**: `./run-muse` serves the owner's `Muse-Glimmer-1.5-30B-NVFP4.basalt` on `:8700` with Muse Glimmer 1.5's own flags and the pack's sampling, and every other launcher points a `museglimmer` pack at it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: A seventh model launcher, `./run-muse`, for the Muse Glimmer 1.5 30B pack the owner downloaded next to the others
on 2026-12-19, with its gate checks, README section, and a pointer to it from `./run`, `./run-hy4`, `./run-ink`,
`./run-deepseek` and `./run-m5`.

**Deliverables**:
1. `run-muse` (T1): `museglimmer` packs only, whole ones only; 6 slots × 1048576, `--kv int8`, effort `xhigh`, the pack's sampling, vision dynamic.
2. Gate steps 1b, 2, 4, 5 and 5b cover it (T1); README section (T1).
3. The five other launchers refuse a `museglimmer` pack by name and point at `./run-muse` (T2).
4. The owner's boot recorded (T3); harvest and close (T4).

**Estimated effort**: Small (the agent's part in one session), plus the owner's boot.

---

## Scope

**In**: `run-muse`, the `museglimmer` arm in `run`, `run-hy4`, `run-ink`, `run-deepseek`, `run-m5`, `RULES.md` § *Project gate*,
`README.md`, this plan.
**Out**: the image; Opencode's model list; tuning past the first boot (`--spec`, slot count, `--kv nvfp4` against `int8`: a plan
of its own with measurements); `--gpu-mode split` over the RTX 4060. Crossing the line → a blocker row in the tracker.

---

## Context

The owner (2026-12-19), while the T5 image built: "While that is working make a ./run-muse
https://huggingface.co/jesdga/Muse-Glimmer-1.5-Basalt/blob/main/README.md", then "Ive already downloaded the model", then,
with `run-muse` written and dry-run but not yet committed: "I am running run-muse now ... feel free to poke it". A new launcher
profile is a plan (`RULES.md` § *When Does a Change Need a Plan?*).

### Pre-Identified Bug/Issue

No launcher serves `museglimmer`. `./run` passes Flash-Next's flags to any pack it does not know; the other four refuse the
pack without naming a launcher that can serve it (2026-12-19, at `86f7dcd`):

```bash
$ P=/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Muse-Glimmer-1.5-30B-NVFP4.basalt
$ DRY_RUN=1 ./run $P          # rc 0: docker run … --gpus device=0 … (Flash-Next's flags)
$ DRY_RUN=1 ./run-m5 $P 2>&1 | tail -2      # rc 1
## /mnt/noir/scratch/ai/llm/models/vllm/jesdga/Muse-Glimmer-1.5-30B-NVFP4.basalt is not a Mistral 5 Nano pack (architecture 'museglimmer', want mistral5).
##   ./run-m5 passes Mistral 5 Nano's flags only.
```

(`./run-hy4`, `./run-ink`, `./run-deepseek` print the same shape, `want hy4flash`, `want inkling2`, `want deepseek41`, rc 1.)

### Why a seventh launcher, and these defaults

Muse Glimmer shares no launcher's flags: KV formats `fp16`/`fp8`/`int8`/`nvfp4`, no `--ple-io`, effort `low`/`medium`/`high`/`xhigh`,
a dense model (no expert tier). So `run-muse` is `run-m5` with Muse's checks, sampling and notes.

The model card (read 2026-12-19) gives only the pack, "Basalt 0.10.0 or later", "text, images, video, tools and the release's own
DFlash 2 drafter", and quality at `--kv int8`; no flags, sampling or context. The defaults come from upstream's guide and the pack:

| Default | Why |
|---|---|
| `MAX_CONTEXT=1048576` | the pack's `museglimmer.context_length`; only the 13 global layers grow with it, 6.9 KiB a position at int8, 6.9 GiB for the whole context beside 16.3 GiB of weights |
| `KV=int8` | every quality and speed figure upstream gives is at `--kv int8` (mean KLD 0.0493 against BF16; `nvfp4`, Meta's recipe, 0.0538); `fp16` is the engine's default at twice the memory, unscored |
| `PARALLEL=6` | the other launchers' count; upstream's batch table rises to 64 slots (236 → 635 tok/s from 1 to 8 requests) |
| `EFFORT=xhigh` | the template's top strength (512); the owner's choice of the top level for `./run-qwen4` (`xhigh`) and `./run-m5` (`max`, kept 2026-12-18) |
| sampling `1.0 / 0.95 / top_k 64`, `min_p 0`, no penalties | the pack's `general.sampling` (`temp` 1.0, `top_p` 0.95, `top_k` 64), passed so the start line shows them; the rest off |
| drafter on, `--spec 16` | the engine's default with the pack's DFlash 2 drafter; upstream 292 / 999 / 199 tok/s against 91 / 89 / 90 without (one 5090) |
| `VISION=dynamic` | the model's one mode, pictures and video |
| one card | the whole model fits; the model splits layers but has no peer mode |

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| The pack is whole, `museglimmer` | 19307681408 bytes = the header's; `general.architecture` `museglimmer`, `general.name` `Muse Glimmer 1.5 30B NVFP4` | `pack_declared_bytes`, `stat`, `pack_arch`, the `meta` section, 2026-12-19 |
| Its sections | `gguf` 17.95 GiB, tokenizer files, `meta` 9.7 MB | `pack_sections`, 2026-12-19 |
| The pack's own numbers | `context_length` 1048576; DFlash `block_count` 5, `block_size` 16, `target_layers` [1, 13, 25, 37, 49]; vision 50 blocks | the pack's `meta` (`museglimmer.*`), 2026-12-19 |
| The pack's sampling | `general.sampling.temp` 1.0, `top_p` 0.95, `top_k` 64; no `min_p` | the pack's `meta`, 2026-12-19 |
| Model card | pack 19.3 GB (17.98 GiB), SHA-256 `81e22de2…`; "Needs Basalt 0.10.0 or later"; quality at `--kv int8`: KLD 0.0493, top-1 93.09% | `huggingface.co/jesdga/Muse-Glimmer-1.5-Basalt` README, read 2026-12-19 |
| KV formats | `fp16` (default), `fp8`, `int8`, `nvfp4` | `src/models/museglimmer/adapter.cpp` (`kv_formats`) at `ae6bfba`; 5b by hand: `--kv k8v5: invalid value; accepted: fp16 (default), fp8, int8, nvfp4` |
| Drafter | DFlash 2, `--spec` = the pack's block (16) unless given, 0 to 16 | `adapter.cpp` (`planned_spec`, `finish_flags`); 5b by hand: `--spec 17: 0 (off) to 16` |
| Slots | up to 64 (`kMaxSlots`), pooled | `adapter.cpp` |
| Context | 1,024 to the pack's `context_length` | `src/models/museglimmer/model.cpp` (`--max-context … is outside 1,024 .. N`) |
| Effort | the template's `low` 8, `medium` 32, `high` 256, `xhigh` 512; `max` → `xhigh`, `none`/`minimal` → `low` | `serve/models/museglimmer.py` (`EFFORTS`, `effort_level`) |
| `--ple-io` | not a `museglimmer` flag | 5b by hand: `unknown argument: --ple-io`, 2026-12-19 |
| Memory | weights 14.6 GiB on the main card; rings of 4,096 positions for the 39 window layers (156 MiB a slot at fp16); 13 global layers grow with the context | `docs/models/museglimmer.md` § *Memory* at `ae6bfba` |
| The v0.10.0 image exists | `cu1343-sm120-ae6bfba` (`5b966e424051`), gate passes on it | Plan 31 T5 (`86f7dcd`) |
| `run-muse`'s flags parse for the pack | `pack flags ok (./run-muse: the model of the pack takes --max-context 1048576 --kv int8 --max-running 6; no card, no plan)`, `--single` the same with 1 | gate step 5b's block, by hand, on the T5 image, 2026-12-19 |
| It is on NFS | `noir40.lan:/main/scratch` nfs4 | `findmnt -T`, 2026-12-19 |
| Host | GPU 0 RTX PRO 6000 97887 MiB, GPU 1 RTX 4060; 125 GiB RAM | `nvidia-smi`, `free -g`, 2026-12-19 |

---

## Step-by-Step Tasks

### T1: `./run-muse`, its gate checks, the README

**File**: `run-muse` (new), `context/plans/RULES.md` § *Project gate*, `README.md`

**What to do**: `run-m5`'s shape; knobs `PACK`, `MAX_CONTEXT` 1048576 (1024..1048576), `KV` int8 (fp16|fp8|int8|nvfp4),
`PARALLEL` 6 (1..64), `EFFORT` xhigh (low|medium|high|xhigh), `VISION` dynamic (off|dynamic), the shared ones; the sampling preset.
Refuse `.ninfer`, `.gguf`/`.safetensors`, a missing, unreadable, non-`BASALTMF` or short pack, and any architecture but
`museglimmer`, naming the five other launchers for theirs. Gate: `run-muse` in 1b's identity list and the expected count
(`11 b` → `12 b`), step 2's comment, a step 4 block on synthetic packs and the real default, the `LOAD_ORDER` loop, steps 5 and 5b.
README: the intro line and § *Muse Glimmer 1.5*.

**Verify**:
```bash
DRY_RUN=1 ./run-muse   # → … --max-context 1048576 --kv int8 --max-running 6 --vision dynamic --reasoning-effort xhigh --temperature 1.0 --top-p 0.95 --top-k 64 --min-p 0 …
# + project gate 1–6 with 2c and 5b; controls: EFFORT=high exported over step 4 → FAIL(dry:muse…); EXTRA_ARGS='--kv k8v5' over 5b → FAIL(pack-flags) ./run-muse
```
Expected: `PRODUCT_B=12`, `dry-run ok`, `flags ok`, eight `pack flags ok` lines including `./run-muse: … --max-context 1048576 --kv int8 --max-running 6`, `imports ok`.

**Commit**: `[basalt][P33][T1][run] add ./run-muse for Muse Glimmer 1.5, with its gate checks and README section`

### T2: the other launchers point a `museglimmer` pack at `./run-muse`

**File**: `run`, `run-hy4`, `run-ink`, `run-deepseek`, `run-m5`, `RULES.md` § *Project gate* step 4, `README.md`

**What to do**: a `museglimmer)` arm in each (`die … serve it with ./run-muse instead.`). Step 4: each refuses
`Fake-Muse.basalt` and the real pack and prints `./run-muse instead`.

**Verify**: the step 4 loop → no `FAIL(dry:muse-pointer)`; the Pre-Identified commands exit 1 naming `./run-muse`; gate 1–6.

**Commit**: `[basalt][P33][T2][run] the other launchers send a Muse Glimmer pack to ./run-muse`

### T3: the owner's boot

**File**: the tracker (Evidence)

**What to do**: owner runs `./run-muse` and uses it (started 2026-12-19 16:50 UTC, before T1's commit, on the file T1 commits).
Agent, read-only: `docker inspect`, `docker logs`, the engine log (weights, drafter, KV pool, VRAM free), requests, tool calls
through `GET /api/monitor?id=`.

**Expected observation** *(written before the boot was read)*:
- **Confirms if**: the start names the pack and `kv=int8 max-running=6 verify-window=16 temp=1.0 top_p=0.95 top_k=64`, loads in file
  order, the drafter is on, requests end `end=stop`, tool calls arrive as `tool_calls` with no `<atem:` markup in `content`.
- **Refutes if**: the start is refused (memory, a flag), failed requests, or tool calls left as text.
- **Within noise**: decode against upstream's 5090 figures (292 / 999 / 199 tok/s): another card, other prompts.

**Commit**: `[basalt][P33][T3][boot] record the owner's ./run-muse boot`

### T4: harvest and close

**File**: `context/distilled.md`, `context/pitfalls.md` as needed, SERIES, `completed/`

**What to do**: Rule D (the model's memory on a 96 GB card; the KV pool's size against VRAM in use), then Rule C.

**Commit**: `[basalt][P33][close] Muse Glimmer 1.5 launcher: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `run-muse` | new launcher | P0 |
| `context/plans/RULES.md` | gate steps 1b, 2, 4, 5, 5b | P0 |
| `run`, `run-hy4`, `run-ink`, `run-deepseek`, `run-m5` | `museglimmer` arm | P1 |
| `README.md` | intro, § *Muse Glimmer 1.5* | P1 |

---

## Open Questions / Risks

1. **Question: `int8` or `nvfp4` KV?** `nvfp4` is Meta's recipe (global layers only, 3.7 KiB a position) and scores a little
   lower (0.0538 against 0.0493). Memory is no constraint here, so `int8` stays unless a measurement says otherwise (out of scope).
2. **Question: is `EFFORT=xhigh` the owner's choice?** *How we'll settle it*: the owner, after T3. A request's `reasoning_effort` wins.
3. **Risk: the boot predates T1's commit.** The owner ran the file as written and dry-run; T1 commits it unchanged, or records any
   change made after the boot started.

---

## Verification Checklist

- [ ] T1: `DRY_RUN=1 ./run-muse` prints `--max-context 1048576 --kv int8 --max-running 6 --vision dynamic --reasoning-effort xhigh` and the sampling preset; gate 1–6 pass with `PRODUCT_B=12` and a `pack flags ok (./run-muse: …)` line; both controls fire
- [ ] T2: `DRY_RUN=1 ./run <the Muse pack>` exits 1 and prints `./run-muse instead`; same for `./run-hy4`, `./run-ink`, `./run-deepseek`, `./run-m5`
- [ ] T3: the owner's boot log names `ae6bfba`'s image and the pack; the start lines quoted; requests `end=stop`; tool calls arrive as `tool_calls`
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
