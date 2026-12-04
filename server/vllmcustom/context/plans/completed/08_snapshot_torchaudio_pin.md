# Plan 08 — Let the main snapshot take torchaudio 2.11.1 / torchvision 0.29.2

> **Status**: done
> **Created**: 2026-12-03
> **Depends on**: N/A
> **Goal**: `container/preflight` accepts a `py3-none` torchvision wheel, and the main snapshot has its own torchaudio pin.
> **Agent**: implementation agent

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: the two build-script edits the `708fea5` repin needs before its pins can be set.

**Deliverables**:
1. `container/preflight` finds wheels tagged `py3-none` as well as `cp312-cp312`.
2. `VLLM_MAIN_TORCHAUDIO_REF`, used by `VLLM_REF=main` only. The release set keeps `v2.11.0`.

**Estimated effort**: Small (under 1 h)

## Scope

**In**: `container/preflight`, the pin block of `container/build`, `container/versions.env`, and the
text that describes them (`RULES.md` gate step 4, `repin.md`, `README.md`).
**Out**: moving any pin. The repin is its own commit, made by following `repin.md`.

---

## Context

vllm#55387 (`3996083d37`, 2026-11-10) moved main to torchaudio 2.11.1 and torchvision 0.29.2, with
torch still 2.14.0. `repin.md` makes that a stop. The owner chose to take the tip (2026-12-03).

### Pre-Identified Bug/Issue

```text
$ VLLM_REF=708fea5… TORCH_VERSION=2.14.0 TORCHVISION_VERSION=0.29.2 TORCHAUDIO_VERSION=2.11.1 FLASHINFER_VERSION=0.7.6 ./container/preflight
##   torchvision: 0.29.2 ✓
##   torchaudio: 2.11.1 ✓
## MISMATCH  torchvision 0.29.2 has no +cu132 cp312/x86_64 wheel at https://download.pytorch.org/whl/cu132/torchvision/
##     -> published: torchvision-0.28.0+cu132 torchvision-0.29.0+cu132 torchvision-0.29.1+cu132 torchvision-0.29.2+cu132
## preflight FAILED — refusing to start a build that cannot finish.
```

The wheel exists as `torchvision-0.29.2+cu132-py3-none-manylinux_2_28_x86_64.whl`. The check only
greps for `cp312-cp312`.

### Why a separate torchaudio pin

Rejected: moving `DEFAULT_TORCHAUDIO_REF`. The release set (vLLM v0.29.0) pins `torchaudio==2.11.0`,
so preflight would then refuse every release build. Rejected: `ALLOW_VERSION_MISMATCH=1`, which also
silences the real mismatches.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| torchaudio 2.11.0 → 2.11.1 changes no C++/CUDA source | packaging, docs, CI, and a looser CUDA check (major only) | `git -C $SRC_DIR/torchaudio diff --stat v2.11.0 v2.11.1`, 2026-12-03 |
| 2.11.1's `setup.py` needs `setuptools.command.bdist_wheel` | torch-build's venv has setuptools >= 77 | `pytorch/requirements-build.txt:5` at v2.14.0, 2026-12-03 |
| `torchaudio-build` compiles at 2.11.1 | unconfirmed | the owner's build |

---

## Step-by-Step Tasks

### T1: preflight accepts py3-none wheels

**File**: `container/preflight`

**What to do**: in `wheel_check`, match `(cp312-cp312|py3-none)`, and say so in the mismatch text.

**Verify**: the command above → `## preflight OK`. A version that does not exist (0.29.9) must still
fail. Then the project gate.

**Commit**: `[P8][T1][preflight] accept py3-none torchvision wheels`

### T2: VLLM_MAIN_TORCHAUDIO_REF

**File**: `container/versions.env`, `container/build`, `context/plans/RULES.md`, `repin.md`, `README.md`

**What to do**: add the variable at today's value (`v2.11.0`), read it in `container/build`'s
`VLLM_REF == main` branch, and make gate step 4 pass torchaudio per command.

**Verify**: gate step 4 → `## preflight OK` for both sets. With the pin block of `container/build`
evaluated alone, `VLLM_REF=main` takes the new variable, a release takes `DEFAULT_TORCHAUDIO_REF`,
and an explicit `TORCHAUDIO_REF=` wins over both.

**Commit**: `[P8][T2][pins] give the main snapshot its own torchaudio pin`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `container/preflight` | wheel tag regex | P0 |
| `container/build` | one line in the `main` branch | P0 |
| `container/versions.env` | new variable | P0 |
| `context/plans/RULES.md`, `repin.md`, `README.md` | describe it | P1 |

## Open Questions / Risks

1. **Risk: the wider regex accepts a wheel the image cannot install.** *Mitigation*: `py3-none` installs
   on any CPython 3, and the platform part (`manylinux…x86_64`) is still required.
2. **Question: does torchaudio 2.11.1 compile against our torch?** deferred — only the owner's next
   `VLLM_REF=main ./container/build` can answer it.

## Verification Checklist

- [x] T1: preflight prints OK for 0.29.2 and still fails for 0.29.9
- [x] T2: preflight prints OK for both sets, and the three precedence cases resolve as stated
- [x] All: the project gate passes, with every skipped or pre-existing finding named in the tracker
- [x] All: step 6 ran, or the tracker says the behavior went unverified at runtime (it did not run)
- [x] All: findings harvested into `context/` (Rule D)
- [x] All: plan and tracker moved to `completed/`, `SERIES.md` marked done (Rule C)
