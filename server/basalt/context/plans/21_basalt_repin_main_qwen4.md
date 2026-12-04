# Plan 21 — Repin Basalt to `main` at `fb5945a` (Qwen4-35B-A3B) and rebuild the image

> **Status**: in-progress
> **Created**: 2026-12-04
> **Revised**: 2026-12-04 — T5 added on the owner's request: a Qwen4 launcher, `./run-qwen4`, which the first version left out of scope
> **Depends on**: Plan 19 T2 (the pin `9085245` this starts from); Plan 12 T1 (`patches/0001`, which must fit the new pin); Plan 20 T1 (`PARALLEL=4` in `./run-ink`); Plan 01 (the image recipe, `./build`, the gate)
> **Goal**: `versions.env` pins Basalt `fb5945a` (`main` on 2026-12-04, unreleased), the image built from it passes the full gate with launchers that pass the slot flag it takes, and `./run` serves the Qwen4-35B-A3B pack on it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Move the pin from v0.6.2 to the latest commit of upstream's `main`, which is where
Qwen4-35B-A3B runs until 0.7.0 is released, and follow the one flag that commit removed.

**Deliverables**:
1. The three launchers pass `--max-running N` to an engine that takes it and `--parallel N` to our
   images of v0.6.2 and older, so a rollback by `IMAGE_OVERRIDE` still starts.
2. `versions.env` at `fb5945a3208863664524124014518fa8a9ec9524`; the image built by the owner; gate 1–6
   with 5b on it; `README.md` names the new pin.
3. The owner's boot of the Qwen4 pack with `./run`, requests answered; the other launchers as they are used.
4. Changed facts harvested into `context/`.

**Estimated effort**: Small (2 h of agent work; the owner's build and boots).

---

## Scope

**In**: `versions.env`, `lib/common.sh`, `run`, `run-hy4`, `run-ink` (the slot flag and the mode line),
gate step 4 in `RULES.md`, `README.md`, plan bookkeeping, `context/` harvest.
`run-qwen4` and its gate checks (T5).
**Out**: new defaults for `PARALLEL`; a move to the v0.7.0
tag (its own plan when it exists); the pack download (the owner's); `patches/0001`, which fits
unchanged; the open rows of earlier plans. If a fix needs to cross this line, **stop** and record the
blocker in the tracker.

---

## Context

The owner asked (2026-12-04), with a link to `jesdga/Qwen4-35B-A3B-Basalt`: "We need to pin to latest
commit on master". Upstream's default branch is `main`; there is no `master`. The model card says the
pack "Needs Basalt 0.7.0 or later (`main` until 0.7.0 is out)", and no `v0.7*` tag exists.

### Pre-Identified Bug/Issue

```text
$ git ls-remote --symref https://github.com/jesdga95/basalt HEAD
ref: refs/heads/main	HEAD
fb5945a3208863664524124014518fa8a9ec9524	HEAD
```

`main` removed `--parallel` from the server and `--batch` / `--slots` from the engine (#1286, "Drop
parallel and --batch"). Every launcher here passes `--parallel`, so on the new pin none would start.
v0.6.2 has no `--max-running`, so a launcher that only switched names could not run the rollback image.

### Why the flag is chosen per image

`slots_flag <image>` in `lib/common.sh` reads the image's `ai.basalt.ref` label: the seven commits we
built through v0.6.2 get `--parallel`, anything else `--max-running`. Rejected: replacing the name outright
(breaks `IMAGE_OVERRIDE` to v0.6.2, the way back from an unreleased pin), and asking the image by
running it (a container start in every dry run).

### Key Facts

`OLD` is `9085245`, `NEW` is `fb5945a`; read from `vendor/basalt` after `git fetch origin`.

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `fb5945a3208863664524124014518fa8a9ec9524`, committed 2026-12-04T13:24:48Z, no tag; `CMakeLists.txt` still says `VERSION 0.6.2` | `git ls-remote --symref`, `git log -1`, `git grep`, 2026-12-04 |
| Distance | 499 commits; `OLD` is an ancestor; 616 files (128 A, 14 D, 474 M) | `git rev-list --count`, `git merge-base --is-ancestor`, `git diff --name-status` |
| Upstream's checks on `NEW` | 20 check runs: 5 success, the other 15 skipped, none failed | GitHub check-runs API, 2026-12-04 |
| Slot flag | server `--max-running N` (1..64); engine `--max-running N`; `--parallel`, `--batch`, `--slots` gone | `git diff OLD NEW -- serve/config.py src/program/cli/arguments.cpp` |
| Slot memory | slots share a KV pool made beside one conversation of the whole `--max-context`; a request waits or a slot is preempted when the pool is short. For Flash-Next and Hy4-flash this replaces a full cache per slot | `[DOC]` `docs/running.md` at `NEW` |
| `patches/0001` | fits: `patch --fuzz=0 --dry-run` on the three files at `NEW`, offsets only. `src/platform/file.cpp` changed in its Windows half | run 2026-12-04 |
| Direct-read callers | one new one, `src/ngram/ple_reader.cpp` (the `--ple-io ram` staging read); it reads buffered when `open_unbuffered` answers -1 | `git grep` at both pins; the source |
| The build | no new required package (NVTX is on when the toolkit has its headers); Python 3.12 minimum, the runtime image has 3.12.3 | `git diff OLD NEW -- CMakeLists.txt cmake requirements.txt`; `RULES.md` § Prerequisites |
| Gate hook | `engine_flags_of` now runs `basalt --list-flags` instead of scanning the binary; same name and return form | `serve/config.py` at `NEW` |
| Qwen4-35B-A3B | architecture `qwen4exp`, the one `./run` serves; `--kv int8` recommended; context up to 1,048,576 | `[DOC]` `docs/models/qwen4-35b-a3b.md` at `NEW` |
| The Qwen4 pack | `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Qwen4-35B-A3B-NVFP4.basalt`, 10.6 GB on disk of the card's 46.2 GB: still downloading | `ls -la`, 2026-12-04 06:2x PST; the model card |

---

## Step-by-Step Tasks

### T1: The slot flag follows the image

**File**: `lib/common.sh`, `run`, `run-hy4`, `run-ink`, `context/plans/RULES.md` (gate step 4), `README.md`

**What to do**: add `slots_flag`; the launchers pass its answer in place of `--parallel`. With
`--max-running` and more than one slot, `./run` and `./run-hy4` say `N slots × up to M (one KV pool)`.
Gate step 4 expects the flag for the image it runs on, and checks both answers against literals.

**Before/After**: `--parallel "$PARALLEL"` → `"$(slots_flag "$RUN_IMAGE")" "$PARALLEL"`.

**Verify**:
```bash
IMAGE_OVERRIDE=stub:none DRY_RUN=1 ./run | grep -o -- '--max-running 3'
IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-9085245 DRY_RUN=1 ./run | grep -o -- '--parallel 3'
# + the full project gate 1–6 with 5b, on the v0.6.2 image
```

**Expected observation**: confirmed by both lines and a gate with no `FAIL`; refuted if step 5 or 5b
names a flag the v0.6.2 image refuses.

**Commit**: `[basalt][P21][T1][run] pass the slot flag the image's engine takes`

### T2: Repin to `fb5945a`, preflight, owner build, gate on the new image

**File**: `versions.env`, `README.md`

**What to do**: 1. Agent: edit `BASALT_SHA` and its comment; `PREFLIGHT_ONLY=1 ./build`; gate steps
1–4. The file stays uncommitted. 2. **Owner**: `./build`. 3. Agent: image id, labels, the build log's
patch and compile lines, gate 1–6 with 5b, step 5's negative control; step 5b's check on the Qwen4 pack
once it is whole; `README.md` (Status, Pins, tags, rollback); commit.

**Before/After**: `BASALT_SHA=9085245e027788e0a08a1d9465d73150b994c2d6` →
`BASALT_SHA=fb5945a3208863664524124014518fa8a9ec9524`.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'patch fits|preflight ok'
EXTRA_ARGS=--no-such-flag <gate step 5>      # → FAIL(flags) --no-such-flag
# + the full project gate 1–6 with 5b
```

**Expected observation**: confirmed by `flags ok`, four `pack flags ok` lines with `--max-running`, and
`imports ok`, from the image labelled `fb5945a…`. Refuted by any `FAIL`. Counts, build time and image
size are noise: record them. If it cannot be fixed in scope, put the old `BASALT_SHA` back by hand.

**Commit**: `[basalt][P21][T2][pins] repin Basalt to fb5945a (main, Qwen4) and rebuild`

### T3: Owner boots — the Qwen4 pack first

**File**: tracker Evidence (read by the agent from the owner's running container)

**What to do**: **Owner**: stop the server on `:8700`, then
`./run-qwen4` and requests as
`cosmo-6000`. `./run`, `./run-hy4` and `./run-ink` with their own packs whenever the owner next uses them.

**Verify**: the container's image id, its words, the start block and the request lines are read.

**Expected observation**: confirmed by an accepted flag set and requests ending `end=stop`; refuted by a
refused flag, a failed load or failed requests. Rates are recorded, not judged: one session is no bench.

**Commit**: `[basalt][P21][T3][boot] record the owner boots on fb5945a`

### T5: `./run-qwen4`, a coding preset over `./run`

**File**: `run-qwen4`, `context/plans/RULES.md` (the gate), `README.md`

**What to do**: owner request (2026-12-04): "make a ./run-qwen4 context window 400k and settings suggested in
(for coding)" the Basalt doc and the two model cards. None has coding-only settings, so it takes Qwen's
thinking-mode set (the model's default mode), effort `high`, and the card's 262,144-token thinking length. A
wrapper that sets `./run`'s knobs: same architecture and flags, so a fourth copy of the docker half is not needed.

**Verify**: `DRY_RUN=1 ./run-qwen4`; the full project gate 1–6 with 5b, with a fifth `pack flags ok` line.

**Expected observation**: confirmed by that line naming `--max-context 400000`; refuted by any `FAIL`.

**Commit**: `[basalt][P21][T5][run-qwen4] add ./run-qwen4: 400k context and Qwen's thinking-mode settings`

### T4: Harvest and close

**File**: `context/distilled.md`, `context/high_level.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: harvest what T1–T3 changed, re-read it, then move the plan and tracker to `completed/`.

**Verify**: every finding the tracker names is in the file it names; the full gate.

**Expected observation**: N/A — bookkeeping.

**Commit**: `[basalt][P21][close] Basalt repin to main for Qwen4: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `lib/common.sh`, `run`, `run-hy4`, `run-ink` | the slot flag | P0 |
| `context/plans/RULES.md` | gate step 4 | P0 |
| `README.md` | the slot knob, Status, Pins | P1 |
| `context/plans/SERIES.md` | bookkeeping | P1 |

---

## Open Questions / Risks

1. **Risk: the pin is an unreleased commit**, with no changelog or *Upgrading* section to check against.
   *Mitigation*: gate steps 5, 5b and 6 on the built image; the v0.6.2 image stays on disk and T1 keeps it usable.
2. **Risk: Flash-Next and Hy4-flash slots now share one KV pool**, so several long conversations at
   once can wait or be preempted. *Mitigation*: T3's boots; the start log's `KV pool` line; `EXTRA_ARGS=--no-kv-pool` where the model takes it.
3. **Risk: `versions.env` is dirty until the owner's build** (Project Rule P1), and launchers refuse
   until an image exists. *Mitigation*: the handoff's `dirty:` line; `IMAGE_OVERRIDE` with the v0.6.2 image.
4. **Question: do `./run`'s defaults suit Qwen4-35B-A3B?** *How we'll settle it*: T3's boot, then an owner decision.
5. **Question (deferred — its own plan): move to v0.7.0 when it is tagged.**

---

## Verification Checklist

- [x] T1: a dry run prints `--max-running 3` for an unknown image and `--parallel 3` for the v0.6.2 one; the gate passes
- [x] T2: the image's `ai.basalt.ref` label is `fb5945a3208863664524124014518fa8a9ec9524`; gate 1–6 with 5b pass on it
- [ ] T3: the Qwen4 pack's boot is recorded with finished requests; each other launcher is recorded or `skipped` with its reason
- [x] T5: `DRY_RUN=1 ./run-qwen4` prints the settings; gate step 5b accepts them for the Qwen4 pack
- [ ] T4: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: findings harvested into `context/` (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
