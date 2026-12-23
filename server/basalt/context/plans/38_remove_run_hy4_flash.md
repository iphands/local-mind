# Plan 38 — Remove `./run-hy4-flash`; let the gate check launchers whose pack is not on disk

> **Status**: in-progress
> **Created**: 2026-12-23
> **Depends on**: Plan 37 T1 (the `14a54d7` image the gate runs on); Plan 34 (the launcher names)
> **Goal**: `./run-hy4-flash` is gone from the tree and from every live reference, the other launchers stay, and the project gate passes with no skipped step while the Flash-Next, Inkling 2 Mini and DeepSeek-V4.1-Flash packs are absent.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: The owner deleted four packs. One launcher goes with its pack; three stay without theirs, so the gate checks those on
small stand-in packs that the engine's own flag parser accepts.

**Deliverables**:
1. `run-hy4-flash` deleted; `preload` without its Hy4-flash default; the other launchers refuse a Hy4-flash pack without naming a launcher.
2. `scripts/stand-in-packs` and gate steps 4, 5 and 5b using it.
3. `README.md`, `AGENTS.md`, `context/` and the plans that waited on a Hy4-flash boot brought in line.

**Estimated effort**: Small

---

## Scope

**In**: the above.
**Out**: the other launchers' behavior; the image and its patches (`0001` and `./preload` still serve DeepSeek's Engram table from NFS);
the engine's Hy4-flash support, which is upstream's; dated records, which keep the old name.

---

## Context

The owner, 2026-12-23: "Yeah I removed the models ... you can remove hy4-flash but leave the other run files for now".

### Pre-Identified Bug/Issue

Gate steps 4 and 5b fail since the packs went (Plan 37 tracker, Evidence, 2026-12-23): 101 and 5 `FAIL` lines, the same on the old pin.

### Why stand-in packs

A launcher reads only a pack's header and `meta`, and the engine parses a model's flags before it looks for a card or a weight. A 2 MiB
file with the architecture (and a context length) therefore gets the same check as the real pack. *Rejected*: skipping an absent
pack's checks, because a skip is not a pass and the kept launchers could rot unseen; dropping them from the gate, for the same reason.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| The engine's pack rules | file ≥ 64 KiB, sections aligned to 2 MiB | `include/basalt/core/model_format.hpp`, `src/core/model_file.cpp` at `14a54d7` |
| A stand-in is judged as a real pack | good flags → `gpu 0: CUDA sees 0 of the 1 GPUs chosen`; Inkling with `--ple-io` → `unknown argument: --ple-io`; DeepSeek with `--kv int8` → `invalid value; accepted: fp8 (default), fp16` | `model_plan` in the `14a54d7` image, 2026-12-23 |
| DeepSeek needs a context length | without one: `--max-context 400000 is past the model's maximum context of 8192 tokens` | the same run |

---

## Step-by-Step Tasks

### T1: Remove the launcher; stand-in packs in the gate

**File**: `run-hy4-flash` (deleted), `preload`, the other `run-*`, `lib/common.sh`, `scripts/stand-in-packs`, `RULES.md`, `README.md`, `AGENTS.md`

**What to do**: as in *Deliverables* 1–2. `./preload` needs a pack named. The stand-in is used only when a kept launcher's default pack is
not on disk, and only for the three whose packs the owner removed; the gate prints each one. The removal and the gate go together: neither
passes the gate alone.

**Verify**: `git ls-files | grep hy4-flash` prints nothing under the root; the full gate 1–6 with 2c and 5b has no `FAIL`; the controls of
5 and 5b fail, on a stand-in as well as on a real pack.

**Commit**: `[basalt][P38][T1][run] remove ./run-hy4-flash; gate launchers without their pack on stand-ins`

### T2: Harvest and close

**File**: `context/distilled.md`, `context/pitfalls.md`, `SERIES.md`, Plans 11, 12, 17

**What to do**: Plans 11 and 17 to `abandoned/` with the reason; Plan 12 T4 (a Hy4-flash boot) `skipped`; the facts harvested; close.

**Verify**: re-read each entry after writing it; then the project gate.

**Commit**: `[basalt][P38][close] remove ./run-hy4-flash: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `context/plans/RULES.md` | steps 1, 2, 4, 5, 5b | P0 |
| `scripts/stand-in-packs` | new | P0 |
| `run-hy4-flash` | deleted | P0 |

---

## Open Questions / Risks

1. **Risk: a stand-in hides an unmounted `/mnt/noir`.** *Mitigation*: Qwen4, Mistral 5 Nano and Muse get no stand-in and fail then.
2. **Risk: a stand-in proves flags, not a load.** *Mitigation*: neither did the real pack in the gate; a boot is the owner's.

---

## Verification Checklist

- [ ] T1: no `run-hy4-flash` in the tree; gate 1–6 with 2c and 5b pass with no `FAIL`; controls fail
- [ ] T2: Plans 11 and 17 in `abandoned/`, each harvested fact re-read (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
