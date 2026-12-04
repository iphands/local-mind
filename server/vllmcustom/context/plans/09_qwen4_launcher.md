# Plan 09 — `./qwen4/run`: serve Qwen4-35B-A3B-FP8 on the RTX PRO 6000

> **Status**: in-progress
> **Created**: 2026-12-03
> **Depends on**: N/A
> **Goal**: a launcher for `Qwen/Qwen4-35B-A3B-FP8` tuned for single-stream decode on this card.
> **Agent**: implementation agent

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: one new launcher, on upstream's `vllm/vllm-openai:qwen4` image until our own can serve the model.

**Deliverables**:
1. `qwen4/run`
2. An owner boot and bench

**Estimated effort**: Small (2 h)

---

## Context

### Pre-Identified Bug/Issue

```text
$ git -C $SRC_DIR/vllm grep -lF Qwen4Moe 708fea576178 -- vllm | wc -l      # also 0 at main 4e6372f45e
0
```

The checkpoint's architecture is `Qwen4MoeForConditionalGeneration`. Support is vllm#71659, open on 2026-12-03.

### Why the upstream image

Rejected: our snapshot image, which cannot load the architecture. Rejected: building the PR branch
ourselves, which costs a build for code that is still changing.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| The recipe's `--kv-cache-dtype nvfp4` | rejected at startup on SM12x | docs preview of vllm#71659, quantized KV cache page, 2026-12-03 |
| GDN projections | BF16 (`modules_to_not_convert`) | `config.json` |
| Sizes | 39.7 GB on the GPU, 20.5 GB n-gram table | safetensors headers, 2026-12-03 |
| uid 1000 works in the upstream image | unconfirmed — confirm in T2 | same Ubuntu 24.04 CUDA base family as ours |

---

## Step-by-Step Tasks

### T1: write the launcher

**File**: `qwen4/run`

**What to do**: follow the call order in `common/_run-lib.sh`. Refuse with a `docker pull` hint when the image is missing.

**Verify**: stubbed docker → the expected `docker … serve` line. Then the project gate.

**Commit**: `[P9][T1][qwen4] add ./qwen4/run`

### T2: boot and bench (owner)

**File**: none

**What to do**: pull the image, boot, run `./bench/bench qwen4`, then A/B `PLE_OFFLOAD=0`, `MOE_BACKEND=humming` and `SPEC_TOKENS`.

**Verify**: the server answers and the bench row names the `qwen4` image.

**Expected observation**:
- **Confirms if**: an A/B arm beats the default by more than the spread of 3 runs.
- **Refutes if**: the default beats every arm.
- **Within noise if**: the ranges overlap.

**Commit**: `[P9][T2][bench] record the first qwen4 boot`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `qwen4/run` | new | P0 |

## Open Questions / Risks

1. **Question: when does our own image take over?** *How we'll settle it*: when vllm#71659 is in `VLLM_MAIN_SHA`.
2. **Risk: none of the tuning is measured on this model.** *Mitigation*: every choice is a knob, and T2 measures them.

## Verification Checklist

- [ ] T1: stubbed launch prints the expected line, and a missing image prints the pull command
- [ ] T2: the server boots and a bench row exists
- [ ] All: the project gate passes, with skips named in the tracker
- [ ] All: findings harvested into `context/`
- [ ] All: plan and tracker moved to `completed/`, `SERIES.md` marked done
