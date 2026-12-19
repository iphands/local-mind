# Plan 35 — `./run-two`: Muse Glimmer 1.5 on :8700 and Qwen4-35B-A3B on :8710, one card

> **Status**: in-progress
> **Created**: 2026-12-19
> **Depends on**: Plan 33 (`./run-muse-glimmer1.5-30b`), Plan 21/27 (`./run-qwen4-35b-a3b`), Plan 34 (the names), Plan 31 T5 (the `ae6bfba` image)
> **Goal**: `./run-two` starts both servers on the RTX PRO 6000, each at 400,000 tokens with its KV held from start, Muse on :8700 and Qwen4 on :8710, through the two launchers' own env knobs, and stops both together.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: The owner (2026-12-19): "what if I want to run muse and qwen4 at the same time (they will fit) we have some port
conflicts... can we resolve this all from env args?", then, after a draft plan: "Lets make a ./run-two script that launches
muse and qwen4 at 400k tokens ... Muse should serve on 8700 and qwen on 8710".

**Deliverables**:
1. T1: `run-two` (new): pre-checks, Muse first, wait for its `/health`, then Qwen4, logs prefixed `[muse]`/`[qwen4]`, Ctrl-C or
   either exiting stops both. No change to any launcher: `PORT`, `NAME`, `ALIAS`, `MAX_CONTEXT`, `EXTRA_ARGS` already reach
   everything. Gate (1b, 2, 4, 5, 5b) and README.
2. T2: the owner's boot of both; memory and a request on each recorded.
3. T3: the standing "one server on :8700" rule reworded for `./run-two`; harvest; close.

**Estimated effort**: Small (agent), plus one owner boot.

---

## Scope

**In**: `run-two`, `RULES.md` § *Project gate*, `README.md`, `AGENTS.md` (the one-server rule), this plan.
**Out**: launcher changes; other pairs of models (the script is these two); MPS or any GPU partitioning; Opencode's config for
the second endpoint. Crossing the line → a blocker row.

---

## Context

### What already works, and what does not

- `PORT` sets `--port` and `-p`, `NAME` the container, `ALIAS` the served name, `MAX_CONTEXT` and `EXTRA_ARGS` reach the engine
  (`EXTRA_ARGS` last; `./run-qwen4-35b-a3b` prepends its preset to it). So the two servers need no new launcher knob.
- `refuse_busy` checks the given port and the names `vllm ninfer ignis $NAME`: a launcher with another `NAME` and `PORT` starts
  beside `basalt` without noticing it. `run-two` therefore checks both ports and all its names itself before starting either.
- **Memory is the real conflict.** Both engines grow their KV into free VRAM by default (`--kv-pool on`; Qwen4's elastic KV keeps its
  ceiling "current as other allocations take or free VRAM", `docs/running.md`). Two growing pools on one card race.
  `--kv-pool full` holds `--max-running` × `--max-context` from start, "the process's VRAM stays flat" (same doc). With it on both,
  each server's memory is fixed once it is up.

### The fit, from recorded starts

- Muse at 400,000 × 6, int8: weights 16.33 GiB (drafter included), KV 6 × 400,000 × 6.9 KiB ≈ 15.8 GiB, rings, a 1 GiB reserve:
  about 34 GiB (Plan 33 T3's start: `KV pool … 6.9 KiB each`, `weights: 16.33 GiB`).
- Qwen4 at 400,000 × 6 (its launcher's default): expert cache 16.88 GiB (all 10,240 slots), 26.61 GiB of KV, 1.35 GiB of int8
  projections, the MTP head 0.74 GiB, a 544 MiB reserve: about 47 GiB (engine log of 2026-12-17 05:58, `expert cache auto: 90.94 GiB
  free … -> 10240 slots`, `the other 26.61 GiB of KV`).
- Together about 81 of 96 GiB. Host RAM: Qwen4's n-gram table 10.73 GiB page-locked, Muse's vision tower and checkpoints about 3 GiB.

### Why Muse first

Muse refuses a `--kv-pool` floor that does not fit; Qwen4 "holds the floor at the end of the start, once the expert cache is placed
… a larger one takes the cache's last slots" (`docs/running.md`). So the rigid one starts on the empty card and the one that adapts
starts second. `run-two` waits for Muse's `/health` before starting Qwen4, so Qwen4 plans against Muse's real footprint.

### Defaults

| Knob | Default | Why |
|---|---|---|
| `MAX_CONTEXT` | `400000` (both) | the owner's figure |
| `KV_POOL` | `full` (both) | flat VRAM per server; `on` brings the race back, a count is a floor |
| `MUSE_PORT` / `QWEN4_PORT` | `8700` / `8710` | the owner's ports |
| `MUSE_NAME` / `QWEN4_NAME` | `basalt` / `basalt-qwen4` | Muse keeps the usual name: every single launcher still refuses while it runs |
| `MUSE_ALIAS` / `QWEN4_ALIAS` | `cosmo-6000` / `cosmo-6000-qwen4` | Opencode's `cosmo-6000` stays on :8700 |
| `MUSE_EXTRA_ARGS` / `QWEN4_EXTRA_ARGS` | empty | per-server extra flags, after `--kv-pool` |
| `READY_TIMEOUT` | `900` s | Muse loaded in 4.3 s from cache, Qwen4 in 15–48 s; NFS cold reads take longer |

Shared knobs (`BUFFERED_IO`, `LOAD_ORDER`, `LOAD_THREADS`, `ALLOWED_HOSTS`, `API_KEY`, `CACHE_DIR`, `IMAGE_OVERRIDE`) reach both;
model knobs a caller may have exported (`PACK`, `PORT`, `NAME`, `ALIAS`, `KV`, `EFFORT`, `PARALLEL`, `EXTRA_ARGS`) are cleared so one
server's value cannot reach the other.

---

## Step-by-Step Tasks

### T1: `./run-two`, its gate checks, README

**File**: `run-two` (new), `context/plans/RULES.md` § *Project gate*, `README.md`

**What to do**: as above. `DRY_RUN=1` runs both launchers' dry runs with the same env, prefixed, and starts nothing. Gate: 1b count
(`12 b` → `13 b`) and identity list, step 2's comment, a step 4 block (both serve lines, ports, names, `--kv-pool full`,
`--max-context 400000`, refusal of a bad `KV_POOL` and of equal ports), step 5's list, step 5b reading each half (`./run-two|muse`,
`./run-two|qwen4`).

**Verify**:
```bash
DRY_RUN=1 ./run-two   # → [muse] … -p 0.0.0.0:8700:8700 … --max-context 400000 … --kv-pool full; [qwen4] … --name basalt-qwen4 -p 0.0.0.0:8710:8710 … --kv-pool full
# + gate 1–6 with 2c and 5b: PRODUCT_B=13, ten pack flags ok; controls: KV_POOL=x refused; EXTRA flag over 5b fails
```

**Commit**: `[basalt][P35][T1][run] add ./run-two: Muse on :8700 and Qwen4 on :8710, one card`

### T2: the owner's boot

**What to do**: owner stops `basalt`, runs `./run-two`, uses both. Agent, read-only: both start blocks (`KV pool`/`elastic`,
expert cache slots, VRAM free), `nvidia-smi`, a request on each, and both at once.

**Expected observation** *(before the boot)*:
- **Confirms if**: Muse starts with `kv-pool full` at 400,000 × 6; Qwen4 then places all 10,240 expert slots (or states how many
  fewer) and holds its KV; `nvidia-smi` about 80–85 GiB and flat under load; requests `end=stop` on both ports.
- **Refutes if**: either start is refused, an out-of-memory error, or VRAM grows under load.
- **Within noise**: each decodes slower while the other works (one card, time-shared).

**Commit**: `[basalt][P35][T2][boot] record the owner's ./run-two boot`

### T3: the rule, harvest, close

**File**: `AGENTS.md` (the one-server bullet), `context/distilled.md`, SERIES, `completed/`

**Commit**: `[basalt][P35][close] ./run-two: <outcome>`

---

## Open Questions / Risks

1. **Risk: the 81 GiB estimate is from two separate boots.** T2 measures it; if Qwen4 gets fewer expert slots it says so and still runs.
2. **Risk: `--kv-pool full` makes Qwen4's KV take expert-cache slots** if room is short. Recorded at T2 from its start line.
3. **Question: alias for Qwen4.** `cosmo-6000-qwen4` unless the owner picks another (`QWEN4_ALIAS`).

---

## Verification Checklist

- [x] T1: the dry run prints both commands as above; gate 1–6 with 2c and 5b pass with `PRODUCT_B=13`; controls fire
- [x] T2: both serve on their ports from one card; VRAM flat under load
- [ ] All: the one-server rule reworded; findings harvested (Rule D); plan + tracker in `completed/`, SERIES done (Rule C)
