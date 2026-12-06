# Plan 24 — Repin Basalt to v0.7.0 (`bf55f01`) for the new Qwen4 pack, and retire `patches/0002`

> **Status**: in-progress
> **Created**: 2026-12-05
> **Depends on**: Plan 21 T2 (the pin `fb5945a` this starts from); Plan 12 T1 (`patches/0001`, which must fit the new pin); Plan 23 T1 (`patches/0002` and gate step 2c, which this plan retires and reworks); Plan 01 (the image recipe, `./build`, the gate)
> **Goal**: `versions.env` pins Basalt `bf55f01` (the `v0.7.0` tag commit), the image built from it carries `patches/0001` only and passes the full gate, and `./run-qwen4` serves the Qwen4-35B-A3B pack of 2026-12-05 on it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Upstream released 0.7.0 and a new Qwen4 pack on the same day, and our `fb5945a` engine cannot load
that pack. Move the pin to the tag and drop the local parser patch, which upstream's own fix has made redundant.

**Deliverables**:
1. `versions.env` at `bf55f01d0fcaa512f683524e24eaae744f4209d8`; `patches/0002-held-fence-calls.patch`
   removed; gate step 2c turned from "our patch fixes the leak" into "the pinned parser takes the call";
   the owner's image; gate 1–6 with 5b on it; `README.md` names the new pin.
2. The owner's `./run-qwen4` boot of the new pack, requests answered.
3. Plan 23 closed as superseded (`abandoned/`, with the reason).
4. Changed facts harvested into `context/`.

**Estimated effort**: Small (1–2 h of agent work; the owner's build and boot).

---

## Scope

**In**: `versions.env`, `patches/`, gate step 2c in `RULES.md`, `README.md`, plan bookkeeping (this plan,
Plan 23's move), `context/` harvest.
**Out**: new launcher defaults; the new 0.7.0 flags (`--stall-seconds`, `--drafter`, `--gap-warnings`,
`--trace-ring`); the pack download (the owner's, done); boots of `./run`, `./run-hy4`, `./run-ink` beyond
recording them when the owner next uses them; the open rows of earlier plans. If a fix needs to cross this
line, **stop** and record the blocker in the tracker.

---

## Context

The owner downloaded the Qwen4 pack at HF commit `1b30702` ("New pack: calibrated NVFP4 experts, int8
dense and head, FP8 hyper-connections", 2026-12-05) and `./run-qwen4` stopped at load. The model card now
says "Needs Basalt 0.7.0 or later." The owner (2026-12-05): "0.7.0 JUST released! Lets repin to 0.7.0 now!"

### Pre-Identified Bug/Issue

The owner's boot on image `cu1343-sm120-fb5945a` (with `patches/0002`), 2026-12-05:

```text
[server] error: /models/Qwen4-35B-A3B-NVFP4.basalt lacks the dense, dense.index, experts, experts.layout or hc8 section
[server] stopped
```

The pack's section table (read with `tools/model_file.py` at `fb5945a`, 2026-12-05): `.basalt` version 2,
sections `tokenizer/*`, `dense`, `dense.index`, `experts`, `experts.layout`, `gguf`, `mtp/*`, `vision/*`,
`dense_i8`, `dflash2`, `head_i8`, `hc_fp8`, `meta`: **no `hc8`**. `fb5945a` requires `hc8` for a `qwen4exp`
pack (`src/models/qwen4exp/load/qfn_run.cpp:57-60` at `fb5945a`), and its source names none of
`hc_fp8`, `dense_i8`, `head_i8` (`grep -rn` over `src` and `tools`, 2026-12-05).

### Why the tag

Rejected: going back to the old pack (HF parent `03fa745`) on `fb5945a`. The old pack also runs on 0.7.0
(changelog, *Upgrading*); the new one is smaller and closer to BF16; and Plan 21 already listed "move to
v0.7.0 when it is tagged" as its follow-up.

### Why `0002` goes

Upstream fixed the same leak in `d7a3f4e2d` ("serve: a fence the thinking left open no longer quotes the
answer's call", 2026-12-04, refs #1306). Our patch's four hunks no longer apply to `serve/frontend.py`, and
gate step 2c's own probe gives the call on the unpatched v0.7.0 parser. That is the signal step 2c was
written to raise ("the day it changes, upstream has fixed the leak and `0002` should go"). Re-fitting the
patch would carry code that upstream has replaced. Rejected: deleting step 2c with the patch. The probe is
the owner's real failing shape, so it stays as a guard that the fix holds on every later pin.

### Key Facts

`OLD` is `fb5945a`, `NEW` is `bf55f01`; read from `vendor/basalt` after `git fetch --tags origin`, 2026-12-05.

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `v0.7.0`, an annotated tag ("Basalt 0.7.0"), on `bf55f01d0fcaa512f683524e24eaae744f4209d8`, committed 2026-12-05 20:26:14 -0500; `CMakeLists.txt` says `VERSION 0.7.0` | `git rev-parse v0.7.0^{commit}`, `git cat-file -p v0.7.0`, `grep VERSION CMakeLists.txt` |
| Distance | 469 commits; `OLD` is an ancestor; 560 files changed | `git rev-list --count`, `git merge-base --is-ancestor`, `git diff --shortstat` |
| The new pack runs on it | 0.7.0 adds the published pack's int8 dense and head, FP8 hyper-connections and stored DFlash 2; "The older pack still runs"; the `.basalt` format "stays version 2" | `[DOC]` `docs/changelog/0.7.0.md` at `NEW`, lines 3, 7, 51 |
| Flags | "no other flag or config key is removed or renamed" besides `--batch`, `--slots`, `parallel` (already gone at `OLD`); every flag the four launchers pass is named in `serve/` or `src/program/` at both pins | `[DOC]` changelog line 56; a `grep -F` of each launcher flag at both pins, 2026-12-05 |
| Slot flag | the new image is unknown to `slots_flag`, so it gets `--max-running` | `lib/common.sh` `slots_flag` (Plan 21 T1) |
| `patches/0001` | fits: `patch --fuzz=0 --dry-run` gives offsets only (+1, +26); `PREFLIGHT_ONLY=1 ./build` prints `patch fits` and the label `0001-buffered-io-switch.patch:9749aedd8f99`, unchanged | run 2026-12-05 |
| `patches/0002` | does not fit: `4 out of 4 hunks FAILED` on `serve/frontend.py` | `patch --fuzz=0 --dry-run`, 2026-12-05 |
| Upstream's fix | the unpatched `NEW` parser, given step 2c's probe: `calls=['write'] tag_in_content=False`; `serve.tests.test_content_fences`: `OK` | run 2026-12-05 on an export of `NEW` |
| The build | no `find_package`, `REQUIRED` or option change in `CMakeLists.txt`; `PREFLIGHT_ONLY=1 ./build` ends `preflight ok`, tag `cu1343-sm120-bf55f01` | `git diff OLD NEW -- CMakeLists.txt`; run 2026-12-05 |

---

## Step-by-Step Tasks

### T1: Repin to `bf55f01`, retire `0002`, rework gate step 2c, owner build, gate on the new image

**File**: `versions.env`, `patches/0002-held-fence-calls.patch` (removed), `context/plans/RULES.md` (step 2c), `README.md`

**What to do**: 1. Agent: `BASALT_SHA` and its comment; `git rm` the patch; step 2c asserts that the
pinned parser takes the call and passes upstream's fence tests, and that any serve-side patch added later
still applies and still takes the call. A `GATE_2C_REV` knob names the commit to export, so the control runs
without touching `vendor/basalt`. Then `PREFLIGHT_ONLY=1 ./build`. All of this stays uncommitted until the
image exists. 2. **Owner**: `./build`. 3. Agent: image id, labels, the build log's patch lines, gate 1–6
with 5b, step 5's negative control, step 2c's negative control; `README.md` (Status, Pins, Build,
patches); commit.

**Before/After**: `BASALT_SHA=fb5945a3208863664524124014518fa8a9ec9524` →
`BASALT_SHA=bf55f01d0fcaa512f683524e24eaae744f4209d8`.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'patch fits|preflight ok'   # one patch, then preflight ok
docker image inspect iphands/basalt-blackwell:cu1343-sm120-bf55f01 --format '{{index .Config.Labels "ai.basalt.ref"}} {{index .Config.Labels "ai.basalt.patches"}}'
GATE_2C_REV=fb5945a <gate step 2c>           # → FAIL(2c) the pinned parser sends the call as text
EXTRA_ARGS=--no-such-flag <gate step 5>      # → FAIL(flags) --no-such-flag
# + the full project gate 1–6 with 5b
```

**Expected observation**: confirmed by the label `bf55f01d…` with `0001` only, `parser ok`, `flags ok`,
every `pack flags ok` with `--max-running`, and `imports ok`. Refuted by any `FAIL`. Build time, size and
counts are recorded, not judged. If it cannot be fixed in scope, put the old `BASALT_SHA` and the patch back.

**Commit**: `[basalt][P24][T1][pins] repin Basalt to v0.7.0 (bf55f01), retire patches/0002`

### T2: Owner boot: `./run-qwen4` on the new pack

**File**: tracker Evidence (read from the owner's running container)

**What to do**: **Owner**: stop the server on `:8700`, run `./run-qwen4`, and use it, including client
turns with tool calls. Agent: `docker inspect`, `docker logs` and the engine log, read-only. `./run`,
`./run-hy4` and `./run-ink` are recorded when the owner next uses them, or marked `skipped` with that
reason at close.

**Verify**: the container's image id is T1's; its start block and request lines are read.

**Expected observation**: confirmed by a load with no `lacks … section` line and requests ending
`end=stop`. Refuted by a failed load or failed requests. One session is no bench, so rates are only recorded.

**Commit**: `[basalt][P24][T2][boot] record the owner's ./run-qwen4 boot on v0.7.0`

### T3: Close Plan 23 as superseded

**File**: `context/plans/23_tool_call_fence_patch*.md` → `abandoned/`, `SERIES.md`

**What to do**: Plan 23's open rows (T3, a client turn on the patched image; T5, harvest) test a patch no
image will carry again. Record the reason (upstream `d7a3f4e2d`, T1's evidence) in its tracker, check that
its findings are in `context/`, `git mv` both files to `abandoned/`, and add the *Abandoned / Superseded*
row. Its upstream draft (T4) is not to be filed: #1306 is fixed.

**Verify**: `ls context/plans/abandoned/23_*`; the SERIES row; the gate.

**Expected observation**: N/A — bookkeeping.

**Commit**: `[basalt][P24][T3][plans] close Plan 23 as superseded by upstream's fence fix`

### T4: Harvest and close

**File**: `context/distilled.md`, `context/high_level.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: harvest what T1–T3 changed, re-read it, then move the plan and tracker to `completed/`.

**Verify**: every finding the tracker names is in the file it names; the full gate.

**Expected observation**: N/A — bookkeeping.

**Commit**: `[basalt][P24][close] Basalt repin to v0.7.0: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `patches/0002-held-fence-calls.patch` | removed | P0 |
| `context/plans/RULES.md` | gate step 2c | P0 |
| `README.md` | Status, Pins, Build, the patch list | P1 |
| `context/plans/SERIES.md` | bookkeeping | P1 |

---

## Open Questions / Risks

1. **Risk: upstream's fence fix is narrower than ours.** Ours ignored any held fence for the call check;
   upstream's (and `e1ac42e7f`, "a block the answer opens after the thinking's fence quotes its calls
   again") may differ on some shapes. *Mitigation*: step 2c keeps our probe, the owner's real shape (a
   closing fence line with a quote after it), as a guard on every pin; T2 watches real client turns.
2. **Risk: `versions.env` is dirty until the owner's build** (Project Rule P1). *Mitigation*: the image
   `cu1343-sm120-fb5945a` stays on disk as the rollback, but only for the old pack (`03fa745`).
3. **Question: do the 0.7.0 defaults change `./run-qwen4`'s behaviour** (DFlash 2 the default drafter on one
   card; continuous batching for Flash-Next, Hy4-flash, Inkling)? *How we'll settle it*: T2's start block
   and engine log name the drafter; the other launchers as they are booted.

---

## Verification Checklist

- [x] T1: the image's `ai.basalt.ref` label is `bf55f01d0fcaa512f683524e24eaae744f4209d8` and `ai.basalt.patches` names `0001` only; gate 1–6 with 5b pass on it; step 2c's control at `fb5945a` fails
- [ ] T2: `./run-qwen4` loads the 2026-12-05 pack with no missing-section error and serves requests `end=stop`; the other launchers are recorded or `skipped` with the reason
- [ ] T3: Plan 23 and its tracker are in `abandoned/` with the reason; SERIES has its row
- [ ] T4: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: findings harvested into `context/` (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
