# Plan 27 — Qwen4-35B-A3B drafts with its MTP layer by default: `DRAFTER=mtp` in `./run-qwen4`

> **Status**: in-progress
> **Created**: 2026-12-07
> **Depends on**: Plan 21 T5 (`./run-qwen4`); Plan 24 T1 (an engine with `--drafter`, v0.7.0 on); Plan 26 (the v0.7.1 image this is booted on)
> **Goal**: `./run-qwen4` passes `--drafter mtp` by default, `DRAFTER=dflash2` gives back the engine's own default, and the owner's boot drafts with the MTP layer and serves.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: The Qwen4 pack now carries Qwen's updated MTP weights (2026-12-07), and the card's numbers say the MTP
drafter with them is about as fast as DFlash 2 on structured output and faster on conversation and prose. The
owner (2026-12-07): "Lets make the new MTP the default in ./run-qwen4 plz".

**Deliverables**:
1. A `DRAFTER` knob in `./run-qwen4` (default `mtp`; `dflash2` is the engine's own one-card default); gate
   step 4 checks it; `README.md`.
2. The owner's boot with the MTP drafter: the start names it, requests end `end=stop`, decode rates recorded.
3. Findings harvested.

**Estimated effort**: Small (under 1 h of agent work; the owner's boot).

---

## Scope

**In**: `run-qwen4`, gate step 4 in `RULES.md`, `README.md`, plan bookkeeping, `context/` harvest.
**Out**: `--spec` depth; the other launchers (no other pack here has a DFlash 2 section); a bench of the two
drafters on this card (a Follow-up of Plan 26, Plan 05's kind of work). If a fix needs to cross this line,
**stop** and record the blocker in the tracker.

---

## Context

### Pre-Identified Bug/Issue

Today `./run-qwen4` passes no `--drafter`, so on one card the engine drafts with DFlash 2:

```bash
DRY_RUN=1 IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-bf55f01 ./run-qwen4 2>&1 | grep -o -- '--drafter[^ ]*' | wc -l
```

```text
0
```

`[DOC]` `docs/models/qwen4-35b-a3b.md` § *Drafting* at `7f065b4`: DFlash 2 "is then the default drafter on one
card (`--drafter mtp` takes the MTP instead …)"; DFlash 2 is "much faster than the MTP on structured output … and
a little slower on prose" (written for the old MTP weights).

### Why a knob with `mtp` as its default

Rejected: `EXTRA_ARGS='--drafter mtp'` by hand. The owner asked for a default; a knob with a validated value also
gives a one-word way back (`DRAFTER=dflash2`) and a gate check.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| The flag | `--drafter mtp\|dflash2` for `qwen4exp`; any other value: `--drafter: mtp or dflash2`, exit 2 | `[SOURCE]` `src/models/qwen4exp/flags.cpp:82-84` at `7f065b4`; the same lines at `bf55f01` |
| Engines that take it | `fb5945a` (2 matches in `flags.cpp`), `bf55f01` (v0.7.0), `7f065b4` (v0.7.1) | `git grep '"--drafter"' <rev> -- src/models/qwen4exp/flags.cpp`, 2026-12-07 |
| The pack has an MTP drafter | the owner's pack is the card's `09bc931b…`, with `mtp/dense`, `mtp/experts`, `mtp/draft_vocab` and Qwen's MTP weights of 2026-12-07 | Plan 26 tracker, Evidence row 2; `[DOC]` `docs/model-file/qwen4-35b-a3b.md` § *Sections* |
| The card's numbers | one request, RTX 5090, `--kv int8 --ple-io ram`, tok/s conversation / structured / prose: DFlash 2 469 / 1,060 / 346; MTP with the old weights 433 / 593 / 385; new MTP weights against old, a separate A B B A run: 460 → 529, 636 → 1,052, 399 → 437. "DFlash 2 and greedy output are unchanged." | `huggingface.co/jesdga/Qwen4-35B-A3B-Basalt` README, read 2026-12-07 (Plan 26 tracker Follow-ups). Not measured on this card |
| Batched serving | the card's concurrency table (1 / 4 / 8 / 32 requests) is for "the default drafter", so DFlash 2; no MTP figure for many requests is given | the same README |

---

## Step-by-Step Tasks

### T1: `DRAFTER` in `./run-qwen4`, gate step 4, README

**File**: `run-qwen4`, `context/plans/RULES.md` (step 4), `README.md`

**What to do**: `DRAFTER=${DRAFTER:-mtp}`, refused unless `mtp` or `dflash2`; the preset gains
`--drafter $DRAFTER`; EXTRA_ARGS still comes last. The header's knob list and "Needs an image" line. Gate step 4:
the default `need qwen4` expects `--drafter mtp`; `DRAFTER=dflash2` gives `--drafter dflash2`; `DRAFTER=x` is
refused. README's `./run-qwen4` section.

**Before/After**:
```bash
preset="--reasoning-effort ${EFFORT:-xhigh} --reasoning-budget-tokens 262144"
# →
preset="--reasoning-effort ${EFFORT:-xhigh} --reasoning-budget-tokens 262144 --drafter $DRAFTER"
```

**Verify**: `DRY_RUN=1 ./run-qwen4` shows `--drafter mtp`; `DRAFTER=dflash2` shows `--drafter dflash2`;
`DRAFTER=x` exits non-zero naming the knob; step 5b's `./run-qwen4` line reads `qwen4exp takes … --drafter mtp …`;
then the full project gate on the v0.7.1 image (Plan 26 T1's build).

**Expected observation**: confirmed by those lines and no `FAIL`. Refuted by 5b refusing `--drafter mtp` for the
pack.

**Commit**: `[basalt][P27][T1][run] ./run-qwen4 drafts with the MTP layer by default (DRAFTER=mtp)`

### T2: Owner boot with the MTP drafter

**File**: tracker Evidence (read from the owner's running container)

**What to do**: **Owner**: `./run-qwen4` on the v0.7.1 image, used as usual. Agent, read-only: the start block
(which drafter loaded), the request lines, decode rates next to Plan 24 T2's DFlash 2 session.

**Verify**: the container's command has `--drafter mtp`; the engine log names the MTP drafter and no DFlash 2.

**Expected observation**: confirmed by the MTP drafter in the start and requests `end=stop`. Refuted by a failed
load or failed requests. Rates are recorded, not judged: one session's mix is no A/B.

**Commit**: `[basalt][P27][T2][boot] record the owner's ./run-qwen4 boot with the MTP drafter`

### T3: Harvest and close

**File**: `context/distilled.md`, this plan + tracker, `SERIES.md`

**What to do**: harvest, re-read, move plan and tracker to `completed/`.

**Verify**: every finding the tracker names is in its file; the full gate.

**Expected observation**: N/A — bookkeeping.

**Commit**: `[basalt][P27][close] Qwen4 MTP drafter by default: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `run-qwen4` | `DRAFTER`, `--drafter` in the preset | P0 |
| `context/plans/RULES.md` | gate step 4's `./run-qwen4` checks | P0 |
| `README.md` | the `./run-qwen4` section | P1 |

---

## Open Questions / Risks

1. **Risk: MTP is slower here for this workload** (structured output was DFlash 2's strong case with the old
   weights; many slots are only measured with DFlash 2). *Mitigation*: `DRAFTER=dflash2 ./run-qwen4` is the way
   back; T2 records rates; a real A/B stays Plan 26's follow-up.
2. **Risk: T1 lands while the Plan 26 pin is uncommitted and the owner's build runs.** *Mitigation*: T1's edits
   touch no file the build reads; T1 commits only after the gate runs on the v0.7.1 image, after Plan 26 T1.

---

## Verification Checklist

- [ ] T1: `DRY_RUN=1 ./run-qwen4` passes `--drafter mtp`, `DRAFTER=dflash2` passes `--drafter dflash2`, `DRAFTER=x` is refused; step 5b reads `--drafter mtp` for the pack; gate 1–6 with 5b pass on the v0.7.1 image
- [x] T2 *(2026-12-12, tracker Evidence row 5)*: the owner's boot has `--drafter mtp`, its engine log names the MTP drafter, requests `end=stop`
- [ ] T3: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: findings harvested into `context/` (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
