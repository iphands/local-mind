# Plan 30 — DeepSeek-V4.1-Flash launcher: `./run-deepseek`

> **Status**: in-progress
> **Created**: 2026-12-16
> **Revised**: 2026-12-16 — T5 added at the owner's request: `scripts/lock-deepseek-engram`, run on noir as root, holds the pack's Engram table in noir's RAM (T3's boot spent 94–99 % of each prompt chunk in Engram reads from NFS)
> **Depends on**: Plan 29 (the v0.8.0 image `cu1343-sm120-bb70ebe`, built 2026-12-15); Plan 14 (the launcher it is shaped after)
> **Goal**: `./run-deepseek` serves the owner's `DeepSeek-V4.1-Flash-1214-UD-IQ1_M.basalt` on `:8700` with DeepSeek's own flags, and every other launcher points a `deepseek41` pack at it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: A fifth model launcher, `./run-deepseek`, for the DeepSeek-V4.1-Flash pack the owner downloaded
next to the others on 2026-12-16, with its gate checks, README section, and a pointer to it from `./run`,
`./run-hy4` and `./run-ink`.

**Deliverables**:
1. `run-deepseek` (T1): `deepseek41` packs only, whole ones only; `--kv fp8 --ple-io direct`, 4 slots × 400000, vision dynamic.
2. Gate steps 1b, 2, 4, 5 and 5b cover it (T1); README section (T1).
3. `./run`, `./run-hy4`, `./run-ink` refuse a `deepseek41` pack by name and point at `./run-deepseek` (T2).
4. One owner boot with a real reply, its start lines quoted (T3); harvest and close (T4).
5. `scripts/lock-deepseek-engram` (T5): run on noir (the NFS server) as root, it reads the pack's `engram` section once and mlocks it, so every Engram row cosmo asks for is in noir's RAM.

**Estimated effort**: Small–Medium (half day), plus the owner's boot.

---

## Scope

**In**: `run-deepseek`, the `deepseek41` arm in `run`, `run-hy4`, `run-ink`, `RULES.md` § *Project gate*, `README.md`, this plan;
`scripts/lock-deepseek-engram` (T5, run on noir, not in any image).
**Out**: the image (no `-DPEER_ADA=ON` build for the RTX 4060 as a peer: a Dockerfile change is its own plan), a
local copy of the pack (`/` has 123 GiB free, the pack is 242 GiB), tuning (`--spec`, `--draft-experts`,
`--pool-workers`: Plan 05's kind of work), the 1017 packs. Crossing the line → a blocker row in the tracker.

---

## Context

The owner asked (2026-12-16): "make a ./run-deepseek that uses the deepseek model I've downloaded (next to the
others)", citing the model cards of `jesdga/DeepSeek-V4.1-Flash-1214-Basalt` and `-1017-Basalt` ("many tricks
from this one work too"). A new launcher profile is a plan (`RULES.md` § *When Does a Change Need a Plan?*).
Engine flags are per model (Plan 11 § *Pre-Identified Bug/Issue*), and no launcher passes DeepSeek's.

### Pre-Identified Bug/Issue

Today `./run` takes the DeepSeek pack and would start it with Flash-Next's flags (`--kv int8`, which the model
refuses at start); the other two refuse it without naming a launcher that can serve it:

```bash
$ P=/mnt/noir/scratch/ai/llm/models/vllm/jesdga/DeepSeek-V4.1-Flash-1214-UD-IQ1_M.basalt
$ DRY_RUN=1 ./run $P 2>&1 | tail -2
docker run --rm --name basalt … serve /models/DeepSeek-V4.1-Flash-1214-UD-IQ1_M.basalt … --gpu 0 --max-context 362144 --kv int8 --ple-io ram --max-running 3 --vision dynamic
== (DRY_RUN) nothing started
$ DRY_RUN=1 ./run-ink $P 2>&1 | tail -2
## /mnt/noir/scratch/ai/llm/models/vllm/jesdga/DeepSeek-V4.1-Flash-1214-UD-IQ1_M.basalt is not an Inkling 2 Mini pack (architecture 'deepseek41', want inkling2).
##   ./run-ink passes Inkling 2 Mini's flags only.
```

(`./run-hy4` prints the same shape, `want hy4flash`. 2026-12-16, on the dirty Plan 29 tree.)

### Why a fifth launcher

The rejected alternative is a preset over `./run`, as `./run-qwen4` is: Qwen4 shares Flash-Next's architecture
and flags, DeepSeek does not (`--kv int8` is refused, `--ple-io ram` would lock 103 GiB). Its flags are Inkling's
shape plus `--ple-io`, so `run-deepseek` is `run-ink` with the Inkling-only pack-format check removed and a
`PLE_IO` knob and NFS note added.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| The pack is whole, `deepseek41` | 259957052610 bytes = the header's; `general.architecture` `deepseek41` | `pack_declared_bytes`, `stat`, `pack_arch` (lib/common.sh) on 2026-12-16 |
| Its sections | experts 123.13 GiB, engram 103.00, dspark/gguf 7.41, gguf 7.07, vision/mmproj 0.91, dense 0.56; expert types 16 17 19 22 | `pack_sections` / `pack_expert_types`, 2026-12-16 |
| It is on NFS | `/mnt/noir/scratch` = `noir40.lan:/main/scratch` nfs4, nconnect=8 | `findmnt -T`, 2026-12-16 |
| KV formats | `fp8` (default), `fp16`; 920 / 3,200 bytes a position | `vendor/basalt/src/models/deepseek41/adapter.cpp` (`kv_formats`), `docs/models/deepseek41.md` § *Memory*, at `bb70ebe` |
| `--ple-io` | `direct` (default) or `ram`; ram reserves the table's RAM before the expert tier is sized | `adapter.cpp` (`finish_flags`); `docs/models/deepseek41.md` § *Memory* |
| Context | 1,024 to the pack's 1,048,576; past it refused with the flags | `adapter.cpp` (`finish_flags`, `plan_context`) |
| Slots | `--max-running` up to 64; one KV pool; tier sized beside one whole context | `docs/models/deepseek41.md` § *Parallel slots* |
| Drafting | DSpark, on; `--spec` default 6, `0` off; 2.41 GiB with 32 experts a stage | `docs/models/deepseek41.md` § *Drafting* |
| A second card | peer mode; an sm_89 peer needs a `-DPEER_ADA=ON` build | `docs/models/deepseek41.md` § *Cards*; `adapter.cpp` (`gpu_modes`) |
| Opencode's context for `cosmo-6000` | 400000 | `opencode/container_data/config/opencode/opencode.jsonc` (`limit.context`), 2026-12-16 |
| The v0.8.0 image exists | `cu1343-sm120-bb70ebe` (`2c337cbfad7e`), patches 0001 + 0003 | `docker images`, `docker image inspect` labels, 2026-12-16 |
| The agent session can run docker | `groups` includes `docker` (995) | `id`, 2026-12-16 (also Plan 29's tracker) |
| Host | GPU 0 RTX PRO 6000 97887 MiB, GPU 1 RTX 4060; 125 GiB RAM | `nvidia-smi`, `free -g`, 2026-12-16 |

---

## Step-by-Step Tasks

### T1: `./run-deepseek`, its gate checks, the README

**File**: `run-deepseek` (new), `context/plans/RULES.md` § *Project gate*, `README.md`

**What to do**: copy `run-ink`'s shape. Knobs: `PACK` (the NFS 1214 UD-IQ1_M pack), `MAX_CONTEXT` 400000
(1024..1048576), `KV` fp8 (fp8|fp16), `PARALLEL` 4 (1..64), `PLE_IO` direct (direct|ram, always passed),
`VISION` dynamic, and the shared ones. Refuse `.ninfer`, `.gguf`, a missing, unreadable, non-`BASALTMF` or
short pack, and any architecture but `deepseek41`, naming `./run`, `./run-hy4`, `./run-ink` for theirs. Print a
note on NFS with `PLE_IO=direct` (with the `./preload` command) and on `PLE_IO=ram`. Gate: `run-deepseek` in 1b's
identity list and the expected count (`9 b` → `10 b`), step 2's comment, a step 4 block on synthetic packs and the
real default, the `LOAD_ORDER` loop, steps 5 and 5b. README: the intro line and a § *DeepSeek-V4.1-Flash* section.
README is dirty with Plan 29's edits: stage only this task's hunks (`git apply --cached` of a diff against HEAD).

**Verify**:
```bash
DRY_RUN=1 ./run-deepseek            # → … --max-context 400000 --kv fp8 --ple-io direct --max-running 4 --vision dynamic; == (DRY_RUN) nothing started
# + project gate steps 1–6 with 2c and 5b (RULES.md § Project gate), every step run (docker reachable)
# negative controls: PLE_IO=ram exported over step 4 → FAIL(dry:deepseek…); EXTRA_ARGS='--kv int8' over 5b → FAIL(pack-flags) ./run-deepseek
```
Expected: `PRODUCT_B=10`, `dry-run ok`, `flags ok`, six `pack flags ok` lines including
`./run-deepseek: … --kv fp8 --ple-io direct --max-running 4`, `imports ok`.

**Commit**: `[basalt][P30][T1][run] add ./run-deepseek for DeepSeek-V4.1-Flash, with its gate checks and README section`

### T2: the other launchers point a `deepseek41` pack at `./run-deepseek`

**File**: `run`, `run-hy4`, `run-ink`, `RULES.md` § *Project gate* step 4

**What to do**: `run` gains a `deepseek41)` arm beside `hy4flash` and `inkling2` (`die … serve it with
./run-deepseek instead.`); `run-hy4` and `run-ink` gain the same arm before their `*)`. Step 4: each of the three
refuses `Fake-DeepSeek.basalt` and the real pack and prints `./run-deepseek instead`. All three files carry Plan
29's uncommitted edits (Rule P1): stage this task's hunks only, as T1 does README.

**Verify**: the step 4 loop over `./run`, `./run-hy4`, `./run-ink` with the synthetic and the real pack → no
`FAIL(dry:deepseek-pointer)`; the Pre-Identified commands now exit 1 naming `./run-deepseek`; gate 1–6.

**Commit**: `[basalt][P30][T2][run] ./run, ./run-hy4 and ./run-ink send a DeepSeek pack to ./run-deepseek`

### T3: the owner's boot

**File**: the tracker (Evidence)

**What to do**: owner runs `./run-deepseek` (after stopping whatever holds `:8700`), pastes the start lines
(`expert homes of 384 per layer: …`, the drafter line, `KV pool`, the load time) and one `/v1/chat/completions`
reply, then a prompt of 10k+ tokens to see whether Engram reads from NFS keep up.

**Expected observation**:
- **Confirms if**: the start names `bb70ebe` and the pack, finishes inside the 900 s start timeout, and a reply ends `end=stop`.
- **Refutes if**: the start is refused (memory, a flag), or a long prompt stalls on Engram reads (watchdog), as Hy4-flash's did (Plan 11 T3).
- **Within noise if**: tok/s differs from the card's 5090 numbers (92–95 tok/s chat/prose): different card, RAM and disk.

**Commit**: `[basalt][P30][T3][boot] record the owner's ./run-deepseek boot`

### T5: `scripts/lock-deepseek-engram`, the Engram table locked in noir's RAM

**File**: `scripts/lock-deepseek-engram` (new; Python 3, standard library only), `README.md` § *DeepSeek-V4.1-Flash*

**What to do**: a program the owner pulls and runs **on noir as root** (or as a systemd unit it prints with
`--print-unit`). It reads the pack's own section table (the layout of `lib/common.sh` `pack_sections`), refuses an
incomplete pack, a non-pack, an unknown section, or a section that would leave less than `--reserve-gib` (32) of
MemAvailable; then reads the section front to back in 1 GiB pieces and mlocks each piece of a shared read-only
mapping (the locked pages are the file's page cache, which nfsd serves), and holds them. SIGTERM/SIGINT releases,
exit 0; a pack path that no longer names the locked file (a re-download) releases, exit 3, so `Restart=on-failure`
locks the new one. `--dry-run`, `--check` (mincore; root only reports truthfully), `--print-unit`.

**Why not vmtouch**: not installed on noir, and `helper` has no sudo; a stdlib script needs nothing installed and
takes its offsets from the pack, not from a number copied here.

**Verify** (on cosmo, no root, a 40 MiB synthetic pack):
```bash
python3 -I scripts/lock-deepseek-engram --dry-run <the NFS pack>   # section engram 103.0 GiB; refuses: cosmo's MemAvailable is too small
# synthetic pack: lock → VmLck = 40960 kB; SIGTERM → rc 0; pack replaced → rc 3;
# ulimit -Sl 1024 -Hl 1024 → "cannot raise RLIMIT_MEMLOCK … run as root", rc 1; incomplete / non-pack / unknown section → rc 1
ssh helper@noir.lan 'python3 -I - --help' < scripts/lock-deepseek-engram   # parses under noir's Python 3.13
# + the project gate 1–6 with 2c and 5b
```

**Expected observation**: confirms if every case above gives its rc and message. On noir (owner): the unit logs
`holding 103.0 GiB locked`, and `BUFFERED_IO=0 ./preload --check <pack>` on cosmo drops from 29.0 ms a row (COLD,
2026-12-16) to under 1 ms. Refuted by an mlock failure under `LimitMEMLOCK=infinity`, or a check still cold while
the unit holds.

**Commit**: `[basalt][P30][T5][noir] add scripts/lock-deepseek-engram: hold the Engram table in noir's RAM`

### T4: harvest and close

**File**: `context/distilled.md`, `context/pitfalls.md` as needed, SERIES, `completed/`

**What to do**: Rule D, then Rule C.

**Commit**: `[basalt][P30][close] DeepSeek-V4.1-Flash launcher: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `run-deepseek` | new launcher | P0 |
| `context/plans/RULES.md` | gate steps 1b, 2, 4, 5, 5b | P0 |
| `run`, `run-hy4`, `run-ink` | `deepseek41` arm | P1 |
| `README.md` | intro, § *DeepSeek-V4.1-Flash* | P1 |
| `scripts/lock-deepseek-engram` | new: run on noir as root (T5) | P1 |

---

## Open Questions / Risks

1. **Risk: Engram rows from NFS stall long prompts** (103 GiB table, `--ple-io direct`). *Mitigation*: `BUFFERED_IO=1`
   keeps rows in this machine's page cache; the launcher prints the `./preload` command; T3's long prompt settles it.
   `PLE_IO=ram` is not the fix here: it leaves about 20 GiB of RAM for 123 GiB of experts.
   *T3's boot (2026-12-16)*: no watchdog stall, but Engram io was 94–99 % of every prompt chunk (105.9 s of a 107.3 s
   4,096-token pass), and noir's array answered a cold row in 29.0 ms. cosmo's RAM cannot hold 103 GiB beside the 51 GiB
   RAM tier; noir's 188 GiB can. Mitigation now T5.
2. **Risk: the start reads 123 GiB of experts from NFS** and may near the 900 s start timeout Plan 25 hit.
   *Mitigation*: `LOAD_ORDER=file` (patch 0003) by default; T3 records the time.
3. **Question: are 4 slots, 400000 tokens and drafting at the engine's default the owner's choices?** *How we'll
   settle it*: the owner, after T3. Upstream measured `--spec 3` best on code (`docs/models/deepseek41.md` § *What it costs*).
4. **Question: the RTX 4060 as a peer** (`--gpu 0,1 --gpu-mode peer`, the 1214 card's tip). *How we'll settle it*:
   deferred — needs a `-DPEER_ADA=ON` image (Dockerfile plan) and the container to see GPU 1; Follow-up.
5. **Risk: Plan 29's uncommitted edits share `README.md`, `run`, `run-hy4`, `run-ink`.** *Mitigation*: stage this
   plan's hunks only (`git apply --cached`), check `git diff --cached` names only them, leave Plan 29's in the tree.

---

## Verification Checklist

- [ ] T1: `DRY_RUN=1 ./run-deepseek` prints `--kv fp8 --ple-io direct --max-running 4`; gate 1–6 pass with `PRODUCT_B=10` and a `pack flags ok (./run-deepseek: …)` line; both negative controls fire
- [ ] T2: `DRY_RUN=1 ./run <the DeepSeek pack>` exits 1 and prints `./run-deepseek instead`; same for `./run-hy4`, `./run-ink`
- [ ] T3: the owner's boot log names `bb70ebe` and the pack; one reply quoted; a 10k+ token prompt's outcome recorded
- [ ] T5: the synthetic-pack cases give their rc and message (VmLck 40960 kB, SIGTERM 0, replaced 3, memlock 1); on noir the unit holds 103.0 GiB and `BUFFERED_IO=0 ./preload --check` is warm
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
