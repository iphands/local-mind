# Plan 20 — Inkling 2 Mini serves four slots by default: `PARALLEL=4` in `./run-ink`

> **Status**: in-progress
> **Created**: 2026-12-02
> **Depends on**: Plan 19 T2 (the v0.6.2 image, which `./run-ink` already serves from); Plan 14 (`./run-ink`, its gate checks)
> **Goal**: `./run-ink` starts four slots by default, each able to reach the whole 362,144-token context at once, with every expert still on the card.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Change `./run-ink`'s `PARALLEL` default from 1 to 4. Nothing else about the launcher moves.

**Deliverables**:
1. `run-ink`: `PARALLEL=${PARALLEL:-4}` and its prose; the gate's step 4 follows; `README.md`.
2. One owner boot with four slots, read from the engine log, recorded.
3. Harvest and close.

**Estimated effort**: Small (under an hour of agent work; one owner boot).

---

## Scope

**In**: `run-ink` (the default, the header lines that say "1 slot" or "not measured"), gate step 4's
Inkling assertions in `RULES.md`, `README.md` (the usage line, the knob row), plan bookkeeping,
`context/` harvest.
**Out**: `PARALLEL`'s accepted range (stays 1..8, the rows one batched pass decodes); `./run` and
`./run-hy4`; `KV`, `MAX_CONTEXT` and the API key; any tuning of how many slots is best (Plan 05);
the owner's running one-slot server, which keeps its words until the owner restarts it.

---

## Context

The owner asked (2026-12-02), after hearing `./run-ink` serves one slot: "make it 4 slots by
default". A launcher default is a plan (`RULES.md` § *When Does a Change Need a Plan?*: "parallel
slots").

### Pre-Identified Bug/Issue

None: one slot is a choice from Plan 14 (v0.5.5, when upstream had not measured Inkling with more),
and the header still says so (`run-ink:9`: "upstream has not measured parallel slots for it"). That
sentence is out of date since v0.6.0, whose changelog leads with "Inkling 2 Mini serves 64 requests
at once on one RTX 5090 (#808)".

Today (`run-ink:66`, `:84`):

```bash
PARALLEL=${PARALLEL:-1}
[[ $PARALLEL =~ ^[1-8]$ ]] || die "PARALLEL must be 1..8, got '$PARALLEL'."
```

### What four slots cost at this pin, from the engine's own sizing

Read at `9085245` in `src/models/inkling2/model.cpp:420-460` and `:585-610`, and
`plan_charge.hpp`, against the start block of the owner's one-slot boot on the same image
(Plan 19 tracker, Evidence row 7):

- **The KV pool is one budget**: what is left on the card after the experts, each slot's own
  buffers, what the slots share and the spare. With one slot it was `68177 MiB`
  (`card plan: 84.30 GiB free; experts 14.62 GiB, the slots' own 0.20 GiB (207.0 MiB each), shared
  and spare 2.90 GiB, the least pool 12.45 GiB`).
- **Three more slots take about 1 GiB from it**: 3 × 207 MiB of their own buffers, 384 MiB of
  batch-window graphs (`kBatchGraphBytes` 3 MiB × `BatchShared::kGraphs` 128, charged only above one
  slot), and the batch scratch growing from 16 to 64 rows of a 320-row, 128 MiB slab (+19 MiB). So
  the pool should be about 67,100 MiB.
- **Four slots at the whole context need about 51,000 MiB**: one slot at 362,144 positions is the
  "least pool", 12.45 GiB (12,749 MiB, the drafter's full layer included), and the pool backs each
  slot's positions as its conversation grows. 4 × 12,749 = 50,996 MiB, plus granule rounding.
- **The experts' fit does not change**: the spill decision charges the least pool, which with the
  shared pool is `max(one slot at the whole context, every slot at one granule)` — the same 12.45 GiB
  at four slots as at one. So every expert should stay on the card.

So the engine's own line should read `KV pool: <about 67,100> MiB, 1448576 positions across the 4
slots (362144 a slot when all are full; one slot can reach 362144)`: four whole-context
conversations at once, with about 16 GiB of the pool to spare. That is a prediction from the code,
not a measurement; T2 reads the real line.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| How the server passes it | `--parallel N` is a server option; the server hands the engine `--batch N` | gate step 5b by hand on the v0.6.2 image with `PARALLEL=4` in the environment, 2026-12-02: `parallel = 4 kv_pool = True`, `inkling2 … --max-context 362144 --kv fp16 --batch 4` (tracker Evidence row 1) |
| The engine's limit | "`--parallel` is refused above what the model batches: Inkling 64"; one batched pass decodes "up to 8 rows" | `docs/changelog/0.6.0.md:72`; `docs/models/inkling2.md` § *Parallel slots* |
| Tokens | "A request alone in its slot gives the same greedy tokens as with `--parallel 1`, and requests decoding together each give the tokens they give alone" | `docs/models/inkling2.md` § *Parallel slots* (upstream's claim, not tested here) |
| Shared, not per slot | the prompt path, the forward's scratch, the drafter's tap; the checkpoint pool ("every chain shares") | the same section; `src/program/serve/session_engine.cpp:555` |
| Long prompts and short ones | from v0.6.1 a long prompt read yields to batch decode windows of other slots | `docs/changelog/0.6.1.md:28` |
| The launcher at 4 | `PARALLEL=4 DRY_RUN=1 ./run-ink` prints `== mode:  4 slots × up to 362144 (one KV pool), …` and `--parallel 4` | tracker Evidence row 1 |
| Gate step 4 today | asserts `--parallel 1` for the synthetic pack (`need ink`) and for the default (`need ink-default`) | `RULES.md` step 4 |

### Rejected Claims

- **"Four slots make one request faster."** No: a request alone decodes as before at best. What four
  slots buy is that a second client (or a sub-agent) does not wait for the first request to finish.
- **"Each slot gets a quarter of the context."** Not at v0.6.0 on: the slots share one pool and each
  can reach `MAX_CONTEXT`; by the sizing above, all four can at once.

---

## Step-by-Step Tasks

### T1: `PARALLEL=4` in `./run-ink`, the gate, the README

**File**: `run-ink`, `context/plans/RULES.md`, `README.md`

**What to do**: the default becomes 4; the header's usage line says `4 slots × up to 362144 (one KV
pool)`; the sentence "upstream has not measured parallel slots for it" is replaced by what v0.6.0
says (64 on an RTX 5090, one pass decodes up to 8 rows); the knob comment's default column says 4
and drops "above 1 is not measured here" for "not measured here past one boot" until T2. Gate step 4:
`need ink` and `need ink-default` expect `--parallel 4`; add `PARALLEL=1` → `--parallel 1` and a
`1 slot ×` mode line, and `PARALLEL=9` refused. `README.md`: the usage line, the knob row.

**Before** (`run-ink:66`):
```bash
PARALLEL=${PARALLEL:-1}
```

**After**:
```bash
PARALLEL=${PARALLEL:-4}
```

**Verify**:
```bash
shellcheck -x run-ink
DRY_RUN=1 ./run-ink | grep -E '^== mode|--parallel 4'      # → 4 slots × up to 362144 (one KV pool); --parallel 4
PARALLEL=1 DRY_RUN=1 ./run-ink | grep -E '1 slot ×|--parallel 1'
PARALLEL=9 DRY_RUN=1 ./run-ink; echo $?                     # → PARALLEL must be 1..8; non-zero
<gate step 5b>   # → pack flags ok (./run-ink: inkling2 takes --max-context 362144 --kv fp16 --batch 4)
# + the full project gate 1–6 with 5b, on the v0.6.2 image
```

**Expected observation**:
- **Confirms if**: step 5b's `./run-ink` line ends `--batch 4` and the other three lines are
  unchanged; step 4 passes with the new assertions, and fails on the old `--parallel 1` expectation
  (the negative control: run the old assertion once against the new launcher).
- **Refutes if**: step 5b fails for `./run-ink` — then the server refuses four slots for this pack
  before loading anything, and the default does not change.
- **Within noise if**: n/a — parser and dry-run checks.

**Commit**: `[basalt][P20][T1][run-ink] serve four slots by default: PARALLEL=4`

### T2: Owner boot with four slots

**File**: tracker Evidence

**What to do**: **Owner**: `docker stop basalt`, `./run-ink`, then use it as usual — two requests at
once if convenient. The agent reads `docker inspect`, `docker logs` and the engine log and sends
nothing itself.

**Expected observation** *(written before the boot)*:
- **Confirms if**: the words carry `--parallel 4`; the engine's `card plan` line says `the slots' own
  0.81 GiB (207.0 MiB each)` and `the least pool 12.45 GiB`; `KV pool: <about 67,100> MiB, 1448576
  positions across the 4 slots (362144 a slot when all are full; one slot can reach 362144)`;
  `weights on the GPU: … experts 14.59 GiB` (none in RAM); requests end `end=stop`, from more than
  one slot (`s2`, `s3`, …) when two overlap.
- **Refutes if**: the start fails with `needs a KV pool of …`; experts move to RAM (`pcie=` above
  0.0%, a `ram=` share above the embedding's 1.0 GiB); the "a slot when all are full" figure is
  below 362144 (then four full conversations at once do not fit, and the owner decides between 4
  slots with less each, fewer slots, or `KV=fp8`).
- **Within noise if**: the pool is a few hundred MiB off the estimate; reply rates with one request
  in flight differ from the one-slot session's. Two overlapping requests each decoding slower than
  one alone is expected (they share a pass through the weights) and is recorded, not called a
  regression.

**Commit**: `[basalt][P20][T2][boot] record ./run-ink with four slots`

### T3: Harvest and close

**File**: `README.md`, `context/distilled.md`, this plan + tracker, `SERIES.md`

**What to do**: the measured pool and per-slot reach into `context/distilled.md`, tagged `[LIVE]`;
`README.md`'s knob row says what was booted; carry Follow-ups. Then `git mv` to `completed/`,
SERIES done.

**Commit**: `[basalt][P20][close] Inkling four slots by default: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `run-ink` | the default, its prose | P0 |
| `context/plans/RULES.md` | gate step 4's Inkling assertions | P0 |
| `README.md` | the usage line, the knob row | P1 |
| `context/plans/SERIES.md` | bookkeeping | P1 |

---

## Open Questions / Risks

1. **Risk: the estimate is wrong and four whole contexts do not fit.** *Mitigation*: the engine
   sizes and reports the pool itself before serving; the T2 line says it, and `PARALLEL=1 ./run-ink`
   is the one-word way back.
2. **Risk: more host RAM.** Each slot has its own drafter context; the checkpoint pool is shared.
   Host RAM is 125 GiB and the one-slot boot used about 16 GiB. *Mitigation*: T2 reads `free -g`.
3. **Risk: the next restart changes behaviour the owner relies on.** With one slot a second request
   waited; with four it runs beside the first and both share the card's passes. *Mitigation*: said in
   the handoff and the README; `PARALLEL=1` keeps the old behaviour.
4. **Risk: the T1 gate runs while the owner's one-slot server is up.** The gate starts no server and
   reads the image only. *Mitigation*: none needed; the running container is not touched.

---

## Verification Checklist

- [x] T1: `DRY_RUN=1 ./run-ink` carries `--parallel 4`; gate step 5b prints `inkling2 takes --max-context 362144 --kv fp16 --batch 4`; `PARALLEL=1` still gives one slot and `PARALLEL=9` is refused *(2026-12-02, tracker Evidence row 2)*
- [ ] T2: the engine's `KV pool:` line for four slots, the expert placement, and finished requests are quoted in the tracker
- [ ] T3: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
