# Plan 32 — Mistral 5 Nano Preview launcher: `./run-m5`

> **Status**: in-progress
> **Created**: 2026-12-18
> **Depends on**: Plan 31 T1 (the v0.9.0 image `cu1343-sm120-e013a79`, the first engine with `mistral5`); Plan 30 (the launcher it is shaped after)
> **Goal**: `./run-m5` serves the owner's `Mistral-5-Nano-Preview-MXFP4.basalt` on `:8700` with Mistral 5 Nano's own flags and Mistral's sampling, and every other launcher points a `mistral5` pack at it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: A sixth model launcher, `./run-m5`, for the Mistral 5 Nano Preview pack the owner downloaded next to the
others on 2026-12-18, with its gate checks, README section, and a pointer to it from `./run`, `./run-hy4`, `./run-ink`
and `./run-deepseek`.

**Deliverables**:
1. `run-m5` (T1): `mistral5` packs only, whole ones only; 6 slots × 1048576, `--kv fp8`, effort `max`, Mistral's sampling, vision dynamic.
2. Gate steps 1b, 2, 4, 5 and 5b cover it (T1); README section (T1).
3. `./run`, `./run-hy4`, `./run-ink`, `./run-deepseek` refuse a `mistral5` pack by name and point at `./run-m5` (T2).
4. One owner boot, its start lines and a reply quoted (T3); harvest and close (T4).

**Estimated effort**: Small (the agent's part in one session), plus the owner's boot.

---

## Scope

**In**: `run-m5`, the `mistral5` arm in `run`, `run-hy4`, `run-ink`, `run-deepseek`, `RULES.md` § *Project gate*, `README.md`, this plan.
**Out**: the image (a peer build for the RTX 4060 is a Dockerfile plan), Opencode's model list, tuning past the first
boot (`--spec`, slot count, context: Plan 05's kind of work), `--draft-vocab`. Crossing the line → a blocker row in the tracker.

---

## Context

The owner (2026-12-18): "I am downloading Mistral-5-Nano-Preview-MXFP4.basalt (in the normal location) see ./qwen4-run
and the mistral model card https://huggingface.co/jesdga/Mistral-5-Nano-Basalt. Make a ./run-m5 that will run this
model optimally". A new launcher profile is a plan (`RULES.md` § *When Does a Change Need a Plan?*).

### Pre-Identified Bug/Issue

No launcher serves `mistral5`. `./run` passes Flash-Next's flags to any pack it does not know, and the model refuses
them at start; the other three refuse the pack without naming a launcher that can serve it (2026-12-18, at `4a5440f`):

```bash
$ P=/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Mistral-5-Nano-Preview-MXFP4.basalt
$ DRY_RUN=1 ./run $P 2>&1 | tail -2      # rc 0 (the docker half elided)
docker run … serve /models/Mistral-5-Nano-Preview-MXFP4.basalt --host 0.0.0.0 --port 8700 --alias cosmo-6000 --allowed-host cosmo.lan --allowed-host cosmo --gpu 0 --max-context 362144 --kv int8 --ple-io ram --max-running 3 --vision dynamic
== (DRY_RUN) nothing started
$ DRY_RUN=1 ./run-deepseek $P 2>&1 | tail -2      # rc 1
## $P is not a DeepSeek-V4.1-Flash pack (architecture 'mistral5', want deepseek41).
##   ./run-deepseek passes DeepSeek-V4.1-Flash's flags only.
```

(`./run-hy4` and `./run-ink` print the same shape, `want hy4flash` and `want inkling2`, rc 1. `--ple-io` is an
`unknown argument` to `mistral5`, gate step 5b's control.) T2's tracker row records these commands' output before and after.

### Why a sixth launcher, and these defaults

The rejected alternative is a preset over `./run`, as `./run-qwen4` is: Qwen4 shares Flash-Next's architecture and flags;
Mistral 5 does not (no `--ple-io`, `--kv` `fp8`/`int8` only, effort levels `low`/`high`/`max`). So `run-m5` is `run-deepseek`
without `PLE_IO` and its Engram note, with `EFFORT`, `--single` and the sampling preset of `./run-qwen4`.

"Optimally", per default, and its source:

| Default | Why |
|---|---|
| `MAX_CONTEXT=1048576` | the model's training length, checked upstream at about 1,035,000 tokens; a position is about 6.4 KB, so the whole context is 6.4 GiB beside 46.2 GiB of experts on a 96 GB card |
| `KV=fp8` | the release's own rows and the format upstream scored (KLD 0.00601); `int8` is the same bytes and unscored |
| `PARALLEL=6` | `./run-qwen4`'s slot count, the owner's for coding (Plan 21); the engine takes up to 64 |
| `EFFORT=max` | Mistral's card: `max` is "most thorough reasoning, suited to complex multi-step task", its coding-agent results are at max; the owner chose the top level for `./run-qwen4` (`xhigh`) |
| sampling `1.0 / 1.0 / 0.005`, `top_k 0`, no penalties | Mistral's card ("temperature=1.0, top_p=1.0 and min_p=0.005"), also the pack's `general.sampling.*`; `top_k 0` because Basalt's own default is 20 and the pack names none |
| drafter on, `--spec 4` | the engine's default and the release's depth (three drafts); upstream: 283 / 447 / 268 tok/s against 204 / 203 / 203 without, on one 5090 |
| `VISION=dynamic` | the model's one image mode |
| one card | a layer split is refused for this model; the RTX 4060 as a peer needs a `-DPEER_ADA=ON` image |

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| The pack is whole, `mistral5` | 59214119810 bytes = the header's; `general.architecture` `mistral5`, `general.name` `Mistral-5-Nano-Preview MXFP4` | `pack_declared_bytes`, `stat`, `pack_arch`, the `meta` section, 2026-12-18 |
| Its sections | experts 46.22 GiB (ggml type 39, MXFP4), gguf 8.90 GiB, tokenizer and meta | `pack_sections`, `pack_expert_types`, 2026-12-18 |
| The model's own numbers | 72 sublayers, 28 expert layers, 512 experts, top 10, one shared; latent 768; context 1048576; vision 30 blocks | the pack's `meta` (`mistral5.*`), 2026-12-18 |
| The pack's sampling | `general.sampling.temp` 1.0, `top_p` 1.0, `min_p` 0.005; no `top_k` | the pack's `meta`, 2026-12-18 |
| Card's sampling and effort | "temperature=1.0, top_p=1.0 and min_p=0.005"; effort Low / High (default) / Max | `mistralai/NemoChonk-Nano-95B-A7B-Preview` model card, read 2026-12-18 |
| Basalt's sampling defaults | engine `top-k 20`, `top-p 0.95`, `temperature 1.0`; a request's value, then the server option, then the pack's, then the engine's | `vendor/basalt/data/flags.toml` at `e013a79`; `docs/configuration/sampling.md` |
| Effort | server choices `none low medium high xhigh max`; the model's settings `low high max` (`medium`→`high`, `xhigh`→`max`) | `data/flags.toml` (`reasoning-effort`); `serve/models/mistral5.py` (`EFFORTS`, `effort_level`) |
| KV formats | `fp8` (default), `int8` | `src/models/mistral5/adapter.cpp` (`kv_formats`); step 5b's control: `--kv fp16: invalid value; accepted: fp8 (default), int8` |
| Drafter | MTP, `--spec 4` unless given; below 2 off and not loaded | `adapter.cpp` (`finish_flags`); `docs/models/mistral5.md` § *Flags* |
| Slots | up to 64 (`max_slots()` = `kWindowSegsMax`), pooled | `adapter.cpp`; `include/basalt/kernels/window_segs.hpp` |
| Context | 1,024 to 1,048,576, no scaling past it | `docs/models/mistral5.md` § *Flags* |
| Memory | projections, head, caches on the main card; every routed expert's home in page-locked RAM, copies on the card as it takes them; a position about 6.4 KB; 512 MiB reserve | `docs/models/mistral5.md` § *Memory*; `src/models/mistral5/model.cpp` (`open_tier`) |
| `--ple-io` | not a `mistral5` flag | step 5b's control: `unknown argument: --ple-io`, 2026-12-18 |
| The v0.9.0 image exists | `cu1343-sm120-e013a79` (`47d727242d9b`), gate passes on it | Plan 31 T1 (`4a5440f`) |
| It is on NFS | `noir40.lan:/main/scratch` nfs4 | `findmnt -T`, 2026-12-18 |
| Host | GPU 0 RTX PRO 6000 97887 MiB, GPU 1 RTX 4060; 125 GiB RAM | `nvidia-smi`, `free -g`, 2026-12-18 |

---

## Step-by-Step Tasks

### T1: `./run-m5`, its gate checks, the README

**File**: `run-m5` (new), `context/plans/RULES.md` § *Project gate*, `README.md`

**What to do**: `run-deepseek`'s shape without `PLE_IO`; `--single`; knobs `PACK`, `MAX_CONTEXT` 1048576 (1024..1048576),
`KV` fp8 (fp8|int8), `PARALLEL` 6 (1..64), `EFFORT` max (low|high|max), `VISION` dynamic (off|dynamic), the shared ones;
the sampling preset. Refuse `.ninfer`, `.gguf`/`.safetensors`, a missing, unreadable, non-`BASALTMF` or short pack, and any
architecture but `mistral5`, naming the four other launchers for theirs. Gate: `run-m5` in 1b's identity list and the
expected count (`10 b` → `11 b`), step 2's comment, a step 4 block on synthetic packs and the real default, the
`LOAD_ORDER` loop, steps 5 and 5b. README: the intro line and § *Mistral 5 Nano Preview*.

**Verify**:
```bash
DRY_RUN=1 ./run-m5     # → … --max-context 1048576 --kv fp8 --max-running 6 --vision dynamic --reasoning-effort max --temperature 1.0 --top-p 1.0 --top-k 0 --min-p 0.005 …
# + project gate 1–6 with 2c and 5b; controls: EFFORT=high exported over step 4 → FAIL(dry:m5…); EXTRA_ARGS='--kv fp16' over 5b → FAIL(pack-flags) ./run-m5
```
Expected: `PRODUCT_B=11`, `dry-run ok`, `flags ok`, seven `pack flags ok` lines including `./run-m5: … --max-context 1048576 --kv fp8 --max-running 6`, `imports ok`.

**Commit**: `[basalt][P32][T1][run] add ./run-m5 for Mistral 5 Nano, with its gate checks and README section`

### T2: the other launchers point a `mistral5` pack at `./run-m5`

**File**: `run`, `run-hy4`, `run-ink`, `run-deepseek`, `RULES.md` § *Project gate* step 4, `README.md`

**What to do**: a `mistral5)` arm in each (`die … serve it with ./run-m5 instead.`). Step 4: each refuses `Fake-M5.basalt`
and the real pack and prints `./run-m5 instead`.

**Verify**: the step 4 loop → no `FAIL(dry:m5-pointer)`; the Pre-Identified commands exit 1 naming `./run-m5`; gate 1–6.

**Commit**: `[basalt][P32][T2][run] ./run, ./run-hy4, ./run-ink and ./run-deepseek send a Mistral 5 pack to ./run-m5`

### T3: the owner's boot

**File**: the tracker (Evidence)

**What to do**: owner stops the server on `:8700`, runs `./run-m5`, uses it. Agent, read-only: `docker inspect`, `docker
logs`, the engine log — the `weights:` line (experts on the card, of 512 a layer; in RAM), the `KV pool` line, the drafter,
the load time, requests.

**Expected observation** *(written before the boot)*:
- **Confirms if**: the start names `e013a79` and the pack, loads in file order with every share complete, the `weights:` line
  shows 512 of 512 experts a layer on the card, `verify-window=4`, requests end `end=stop`, tool calls arrive as `tool_calls`.
- **Refutes if**: the start is refused (memory at `--max-context 1048576`, a flag), fewer than 512 a layer on the card (then the
  context or slot count is costing experts: drop `MAX_CONTEXT` to 400000 and compare), or failed requests.
- **Within noise**: decode against upstream's 5090 figures (283 / 447 / 268 tok/s with MTP): another card, and every expert resident here.

**Commit**: `[basalt][P32][T3][boot] record the owner's ./run-m5 boot`

### T4: harvest and close

**File**: `context/distilled.md`, `context/pitfalls.md` as needed, SERIES, `completed/`

**What to do**: Rule D (Basalt's sampling defaults under a pack that names fewer keys; the model's memory on a 96 GB card),
then Rule C.

**Commit**: `[basalt][P32][close] Mistral 5 Nano launcher: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `run-m5` | new launcher | P0 |
| `context/plans/RULES.md` | gate steps 1b, 2, 4, 5, 5b | P0 |
| `run`, `run-hy4`, `run-ink`, `run-deepseek` | `mistral5` arm | P1 |
| `README.md` | intro, § *Mistral 5 Nano Preview* | P1 |

---

## Open Questions / Risks

1. **Question: do all 512 experts a layer stay on the card at `--max-context 1048576` and six slots?** By the sizes (46.2 GiB of
   experts, about 6 GiB of the rest on the card, 6.4 GiB of cells for one whole context, 201 MiB a slot) they should.
   *How we'll settle it*: T3's `weights:` line. RESOLVED (T3, 2026-12-18): `512 of 512 a layer` on the card, KV pool 7771 MiB; card at 57 GiB of 96.
2. **Risk: every expert's home is page-locked RAM** (about 46 GiB of this host's 125), even when the card holds them all, per
   upstream's guide. *How we'll settle it*: T3's `weights:` line names the RAM share; on this card Qwen4's shared tier kept 0.5
   GiB in RAM (Plan 29 T3), so it may not. RESOLVED (T3, 2026-12-18): it does: `expert homes … RAM 512`, `46.31 GiB in RAM`, plus
   3.11 GiB of the image encoder and 1.50 GiB of embedding; the host kept 60 GiB available. Accepted: decode never reads them.
3. **Question: is `EFFORT=max` the owner's choice, or `high` (the release's default, faster)?** *How we'll settle it*: the owner,
   after T3. A request's `reasoning_effort` wins either way. **Settled 2026-12-18**: the owner, after four hours of use,
   "keep effort max as the default". `run-m5` unchanged.
4. **Risk: Opencode's `limit.context` for `cosmo-6000` is 400000**, below this launcher's 1048576. Harmless (the client stops
   first); raising it is Opencode's config, out of scope.
5. **Risk: long prompts read slower as they grow** (upstream: "a prompt-read rate that falls with the length"). Recorded, not fixed.

---

## Verification Checklist

- [x] T1: `DRY_RUN=1 ./run-m5` prints `--max-context 1048576 --kv fp8 --max-running 6 --vision dynamic --reasoning-effort max` and the sampling preset; gate 1–6 pass with `PRODUCT_B=11` and a `pack flags ok (./run-m5: …)` line; both controls fire
- [x] T2: `DRY_RUN=1 ./run <the Mistral pack>` exits 1 and prints `./run-m5 instead`; same for `./run-hy4`, `./run-ink`, `./run-deepseek`
- [x] T3: the owner's boot log names `e013a79` and the pack; the `weights:` line quoted; requests `end=stop`; tool calls arrive as `tool_calls` (tracker Evidence, 22:01 UTC)
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
