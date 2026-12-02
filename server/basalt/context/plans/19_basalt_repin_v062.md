# Plan 19 — Repin Basalt to v0.6.2 and rebuild the image

> **Status**: in-progress
> **Created**: 2026-12-02
> **Depends on**: Plan 16 T2 (the pin `111b050` this starts from, `-DBASALT_MODELS=all`, the launchers without `--slot-full-context`); Plan 12 T1 (`patches/0001`, which must fit the new pin); completed Plan 18 (`./run-ink`'s pack-format check, whose reason is one engine's rule); Plan 01 (the image recipe, `./build`, the gate)
> **Goal**: `versions.env` pins Basalt `9085245` (v0.6.2), the image `iphands/basalt-blackwell:cu1343-sm120-9085245` is built from it with the buffered-io patch, the full gate passes against that image, and each launcher the owner serves from boots its pack on it with requests answered.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Move the Basalt pin from `111b050` (v0.6.0) to the v0.6.2 tag commit, two releases on.
The pin is the only build input that changes; one launcher message is reworded because the rule it
states stopped being true of the engine.

**Deliverables**:
1. `./run-ink`'s pack-format check says what is true at both pins (v0.6.0 cannot decode a Q8_0
   layer; v0.6.1 on has a path for it that is unbooted here), and still refuses on the pinned image.
2. `versions.env` at `9085245e027788e0a08a1d9465d73150b994c2d6`; image `cu1343-sm120-9085245` built
   by the owner, labelled with the patch; gate 1–6 (with 5b) pass on it; `README.md` names the new
   pin and tag.
3. Owner boots — `./run-ink`, `./run`, `./run-hy4` — each with requests answered, recorded.
4. Changed facts harvested into `context/`.

**Estimated effort**: Small (2 h of agent work; the owner's build and boots).

---

## Scope

**In**: `versions.env`, `run-ink` (the words of one check, not its behaviour), `README.md`, plan
bookkeeping, `context/` harvest; `Dockerfile`, `Dockerfile.dockerignore` and the gate snippets in
`RULES.md` **only if** the build or the gate finds a reason (the pre-read found none).
**Out**: letting `./run-ink` serve a Q8_0-layer pack on the pinned image (after a boot shows the new
path works; Follow-ups); `KV=int8` and `KV=nvfp4` for `./run-ink`, `--kv k8v5` and `--kv nvfp4` for
`./run`, `PARALLEL` above 8 (launcher knobs with their gate assertions; owner decisions); an API-key
default; narrowing `BASALT_MODELS` (two more models are built now); a second card or any `gpu-mode`;
the open rows of Plans 08 and 10–17; re-targeting Plan 09's audit; the CUDA base pins; `./publish`
runs; `patches/0001` itself — it fits unchanged, and editing even its prose header would change the
hash the image label carries. If the patch stops fitting or a fix needs to cross this line, **stop**
and record the blocker in the tracker.

---

## Context

The owner asked (2026-12-02): "repin to 0.6.2". A pin change is a plan (`RULES.md` § *When Does a
Change Need a Plan?*). Precedent and method: `15_basalt_repin_v057.md` (a pin-only repin) and
`16_basalt_repin_v060.md` (one that was not).

State when the request came: tree clean at `9533e7b`; the pin at `111b050`; the owner's `./run-ink`
of 2026-11-28 still up on the v0.6.0 image, read and recorded before anything moved (Plan 16
tracker, Evidence row 13: 609 requests, all `end=stop`). `./run` and `./run-hy4` have never been
booted on v0.6.0.

### Pre-Identified Bug/Issue

Not a bug: upstream released past the pin twice.

```text
$ git ls-remote --tags https://github.com/jesdga95/basalt.git | tail -4
42bd7e6053e2b4eb951d5918bde32c8ea43d4bbf	refs/tags/v0.6.1
5d7ebe38f8401c15bbd08bdb933d7ac623d046c4	refs/tags/v0.6.1^{}
0055569f58f72fe67b60c30d107c2e8ef8cf6a53	refs/tags/v0.6.2
9085245e027788e0a08a1d9465d73150b994c2d6	refs/tags/v0.6.2^{}
```

One thing in this project does follow from it. `./run-ink` refuses a pack with an expert format
other than NVFP4 or MXFP8 "which the pinned engine cannot decode". At the new pin the engine has a
second branch for such layers (`src/models/inkling2/session.cpp:1726-1748` at `9085245`):

```cpp
        const bool fast_experts = (w.gu_type == 40 || w.gu_type == 46) && w.d_type == w.gu_type;
        if (fast_experts) {
            experts_gate_up(ec, k.stream);
            …
        } else {   // Q8_0 / other native expert formats (e.g. DQ8 packs' layers 20-23)
            bk::native_quantize_q8_1(nrm, x.xq_[0], (int) E, rows, k.stream);
            bk::native_expert_grouped(ec.L, …);
```

So the launcher's sentence is false of v0.6.2 as written. Whether that branch serves the old pack
here is unknown until it is booted, and completed Plan 18 exists because "should load" was taken as
enough once.

### Key Facts

Read on 2026-12-02 from the objects of `v0.6.2` in `vendor/basalt`, fetched by the agent with
`git -C vendor/basalt fetch origin` (the checkout stayed at `111b050`, clean). `OLD` is `111b050`,
`NEW` is `9085245`.

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `9085245e027788e0a08a1d9465d73150b994c2d6` = `refs/tags/v0.6.2^{}` (annotated tag `0055569f`, unsigned, "Basalt 0.6.2"), committed 2026-12-02 | `git ls-remote --tags`; `git cat-file -p v0.6.2` |
| Distance | 507 commits: 505 to v0.6.1 (`5d7ebe38`), 2 more to v0.6.2 | `git rev-list --count OLD..NEW`, and per tag |
| Files | 677 changed: 156 added, 3 deleted, 518 modified; 235 under `src/models` (qwen4exp 85, glm5next 39, inkling2 38, deepseek41 30, hy4flash 21, ernie55 19, qwen35 3) | `git diff --no-renames --name-status OLD NEW` |
| v0.6.2 itself | "0.6.1 with one fix, nothing else from `main`": DeepSeek-V4.1-Flash's Engram staging (#1134). "Nothing changes: no flag or config key is removed or renamed." | `[DOC]` `docs/changelog/0.6.2.md` at `NEW` |
| v0.6.1 *Upgrading* | "No flag or config key is removed or renamed. `--no-kv-pool` is refused with one slot"; "`-DBASALT_MODELS` takes `qwen35moe` and `glm5next` beside the others; `all` builds them." Format and config versions stay 2 | `[DOC]` `docs/changelog/0.6.1.md` at `NEW` |
| `patches/0001`'s three files | byte-identical at both pins: `include/basalt/platform/file.hpp` `8eac14e158ed`, `src/platform/direct_file.cpp` `d4d6a0689cf3`, `src/platform/file.cpp` `103a7517b79b` | `git rev-parse OLD:<f>` and `NEW:<f>` for each; none is in the changed-file list |
| The build | `CMakeLists.txt`: the version, new sources and tests, two model blocks; no new `find_package`, no change to `cmake_minimum_required`. `requirements.txt`, upstream's `Dockerfile` and `.dockerignore` are not in the changed list | `git diff OLD NEW -- CMakeLists.txt cmake/models.cmake`; the name list |
| Models built by `all` | nine, was seven: `qwen4exp deepseek41 qwen35 qwen35moe hy4flash inkling2 ernie55 gemma4 glm5next` | `cmake/models.cmake:6` at `NEW` |
| A new runtime file | `data/draft-vocab/inkling2-dflash2.txt`, read from `<install root>/data/draft-vocab/` by Inkling's DFlash 2 drafter when no `--draft-vocab` is given. Our runtime stage copies `data/` whole, and `Dockerfile.dockerignore` does not exclude it. The MX8 pack's drafter is DSpark | `src/models/inkling2/dflash2.cpp:106-116` at `NEW`; `Dockerfile`; the v0.6.0 engine log line `drafter: DSpark` |
| Inkling 2 Mini, expert formats | the fast kernels' check is unchanged (`check_call`, now `kernels/experts.cu:210-214`); the caller takes them only for 40 or 46 and sends anything else to `native_expert_grouped` (#917) | the excerpt above; `git grep experts_gate_up NEW -- src/models/inkling2`: one caller |
| Inkling 2 Mini, `--kv` | `fp16` (default), `fp8`, `int8`, `nvfp4`; `./run-ink` takes the first two | `src/models/inkling2/adapter.cpp:55-66` at `NEW`; `run-ink` |
| Hy4-flash, `--ple-io` | still `direct` or `ram`; the log line is now `Engram table %.2f GiB %s (--ple-io ram) in %.1f s` with `locked in RAM` or `loaded (not locked)` | `src/models/hy4flash/model.cpp:373-374, 572-574` at `NEW` |
| Hy4-flash, "a pack larger than RAM" (#800) | experts that neither the card nor RAM holds are read from the pack. On this card every expert was in VRAM (Plan 11: 512 of 512 a layer), so the path is not expected to run | `[DOC]` the changelog; `git diff 1d99cab96^1 1d99cab96 -- src/models/hy4flash` |
| The server, new routes | `POST /sleep`, `/wake`; `POST /v1/completions`; KoboldCpp's `/api/v1/generate`, `/api/extra/generate/stream`, `/api/extra/tokencount`. With no API key `_authorized` answers yes; the state-changing ones also want the server's own page or no `Origin` header, which is any non-browser client | `serve/handler.py:44-58, 389-398, 535-584, 679-704` at `NEW` |
| The server's parser | two new options (`--more-samplers`, `--gbnf-grammar`), one new refusal (`kv-pool off takes parallel 2 or more`); no option removed in the diff | `git diff OLD NEW -- serve/config.py` |
| The v0.6.0 image | `44f63f015ff8`, 3,513,833,570 bytes, patch label `0001-buffered-io-switch.patch:9749aedd8f99`; stays on disk as the rollback | `docker images`, `docker image inspect` |

### Rejected Claims

- **"v0.6.2 serves the old Q8_0 Inkling pack again."** The source has a branch for it; nothing here
  has run it. The launcher keeps refusing on the pinned image and says how to try.
- **"Two more models make the image a different thing."** They are two more libraries in one binary
  nobody here loads; a longer build and a larger image are expected and recorded, not acted on.

---

## Step-by-Step Tasks

### T1: `./run-ink`'s format check says what is true at both pins

**File**: `run-ink`, `README.md`, `context/distilled.md`

**What to do**: Behaviour stays: a pack with an expert format other than 40 or 46 is refused when no
`IMAGE_OVERRIDE` is set (reported in a dry run), and is a note when one is. The words change — the
reason is no longer "the pinned engine cannot decode" but that Basalt 0.6.0 cannot decode it and no
later engine has been booted on it here; the refusal names the way to try the pinned image on
purpose (`IMAGE_OVERRIDE=<that image> ./run-ink <pack>`) beside the default pack and the v0.5.7
image; the note no longer says "0.6.0 and later". The gate's phrases (`cannot decode`, `format 8`,
`a real run would refuse`, `== note:`) are kept, so `RULES.md` does not change. `distilled.md`'s
Inkling entry gets a dated line for the new branch, tagged `[SOURCE]`.

**Verify**:
```bash
shellcheck -x run-ink lib/common.sh
OLD=/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Inkling-2-Mini-NVFP4-q8.basalt
DRY_RUN=1 ./run-ink "$OLD" 2>&1 | grep 'would refuse'                       # → names 0.6.0, not "the pinned engine"
IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 DRY_RUN=1 ./run-ink "$OLD" | grep '== note'
# a real ./run-ink "$OLD" with a stub docker first on PATH → the refusal, exit 1, no `docker run`
# + the full project gate 1–6 with 5b (on the v0.6.0 image: the pin has not moved yet)
```

**Expected observation**:
- **Confirms if**: the three outputs carry the new words, the default dry run (the MX8 pack) says
  nothing about formats, and gate step 4 passes unchanged.
- **Refutes if**: a gate assertion keyed on a phrase stops matching — then the phrase was changed,
  which this task does not mean to do.
- **Within noise if**: n/a.

**Commit**: `[basalt][P19][T1][run-ink] say which engines cannot decode a Q8_0 expert layer`

### T2: Repin to `9085245`, preflight, owner build, gate on the new image

**File**: `versions.env`, `README.md`; `Dockerfile`, `Dockerfile.dockerignore` and the `RULES.md` gate snippets only if the build or the gate finds a reason

**What to do**, in this order — nothing is committed until step 5:
1. Agent: edit `versions.env` (below). The file stays dirty until step 5.
2. Agent: `PREFLIGHT_ONLY=1 ./build` — checks `vendor/basalt` out at the new SHA, runs
   `git apply --check` on `patches/0001`, resolves both CUDA digests, lints. Wanted:
   `== patch fits: 0001-buffered-io-switch.patch`, last line `preflight ok`. Then, in the checked-out
   tree, `grep -rn 'open_unbuffered\|DirectFile' src include`: a caller that is new since `111b050`
   and has no cached path when `open_unbuffered` answers -1 is a stop. Then gate steps 1–4 on the
   dirty tree. Hand off with `dirty: versions.env (mine, in progress)`.
3. **Owner**: `./build` → `iphands/basalt-blackwell:cu1343-sm120-9085245`. Log:
   `captures/build_<date>_9085245.log`. The running `basalt` container is not touched by a build.
4. Agent: the image id, size and labels (`ai.basalt.ref`, `ai.basalt.patches`); the build log's
   `== applying 0001-buffered-io-switch.patch` line, the compile step's time and target count and
   the model list; `basalt --version` from the image (new in v0.6.1); gate 1–6 with 5b, steps 5, 5b
   and 6 against the new image; step 5's negative control.
5. Agent: `README.md` (Status, Pins, tag names, the model count, the rollback lines), tracker row,
   commit.

**Before**:
```bash
# Basalt: v0.6.0, the tag's commit (owner decision 2026-11-28, Plan 16). Was 400b411c (v0.5.7,
# Plan 15); before that ff0b978d (v0.5.5, Plan 13), ad274aa8 (v0.5.0, Plan 10), d3b75742 (v0.4.1,
# Plan 08) and dc047a77 (main on 2026-11-04, the v0.2.1 engine).
BASALT_REPO=https://github.com/jesdga95/basalt.git
BASALT_SHA=111b050dac1f1ab2c561b57815cfb6791e0ab31f
```

**After**:
```bash
# Basalt: v0.6.2, the tag's commit (owner decision 2026-12-02, Plan 19). Was 111b050d (v0.6.0,
# Plan 16); before that 400b411c (v0.5.7, Plan 15), ff0b978d (v0.5.5, Plan 13), ad274aa8 (v0.5.0,
# Plan 10), d3b75742 (v0.4.1, Plan 08) and dc047a77 (main on 2026-11-04, the v0.2.1 engine).
BASALT_REPO=https://github.com/jesdga95/basalt.git
BASALT_SHA=9085245e027788e0a08a1d9465d73150b994c2d6
```

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'patch fits|preflight ok'                # → both lines
img=$(bash -c 'source lib/common.sh; load_pins; image_for_pin'); echo "$img"     # → an iphands/basalt-blackwell tag
docker image inspect -f '{{index .Config.Labels "ai.basalt.ref"}}' "$img"         # → 9085245e027788e0a08a1d9465d73150b994c2d6
docker image inspect -f '{{index .Config.Labels "ai.basalt.patches"}}' "$img"     # → 0001-buffered-io-switch.patch:9749aedd8f99
EXTRA_ARGS=--no-such-flag <gate step 5>                                         # → FAIL(flags) --no-such-flag
# + the full project gate 1–6 with 5b
```

**Expected observation**:
- **Confirms if**: the build log shows `== applying 0001-buffered-io-switch.patch` with no fuzz or
  reject and the compile finishes with nine models; step 5 prints `flags ok (…)`, step 5b four `pack
  flags ok` lines with the words each launcher passes today, and step 6 `imports ok (N serve
  modules)`, all from the image labelled with the new SHA.
- **Refutes if**: the patch does not apply; the build stops on a missing tool or path; step 5 or 5b
  names a flag a launcher passes; step 6 names a module that needs a file our runtime stage does not
  copy (`serve/models/glm5next.py` is new and imports are checked per module).
- **Within noise if**: the flag and module counts differ from the v0.6.0 image's (166 engine flags
  known, 52 serve modules), the build is slower than 367 s and 502 targets, or the image is larger
  than 3.51 GB — only `FAIL` lines matter. Record the figures.

If the build or gate fails in a way this plan's scope cannot fix: put the old `BASALT_SHA` line and
its comment back by hand (nothing was committed, so no `git restore`), re-run `PREFLIGHT_ONLY=1
./build` so `vendor/basalt` returns to `111b050`, and record the blocker. The old image stays on disk.

**Commit**: `[basalt][P19][T2][pins] repin Basalt to 9085245 (v0.6.2) and rebuild`

### T3: Owner boots — `./run-ink`, `./run`, `./run-hy4` — with requests answered

**File**: tracker Evidence (read by the agent from the running container)

**What to do**: **Owner**: `docker stop basalt`, then the launcher wanted — `./run-ink` first, as the
one in daily use — and requests from the owner's own client as `cosmo-6000`. The agent reads `docker
inspect basalt`, `docker logs basalt` and the engine log under `storage/cache/basalt/` and records
the image id, the words, the start block and the request lines. The agent sends no request of its
own to a one-slot server. `./run` and `./run-hy4` the same way, whenever the owner next serves from
them; a `./run-hy4` boot from NFS with no `./preload` and a prompt of 14,150 tokens or more is also
Plan 17 T2, and either boot is also one of Plan 16 T3's.

**Verify**: the logs are read, not inferred (`RULES.md` § *Project gate* → Look at it).

**Expected observation**:
- **Confirms if**: the container's image id is the one labelled `9085245…` and its words name the
  pack asked for; the engine accepts each launcher's flags; requests finish with `end=stop`. For
  `./run-ink`: the MX8 pack loads with every expert on the card. For `./run`: `slots 3 × 362144`
  with no `--slot-full-context`. For `./run-hy4`: `Engram table … locked in RAM`.
- **Refutes if**: the engine refuses a flag value, caps the context below 362144, ends requests
  with an error, or stalls on a prompt — then the setting is a new owner decision, not a silent
  edit, and the v0.6.0 image is the way back for Inkling.
- **Within noise if**: load time, rates and the VRAM/RAM split differ from v0.6.0's (Plan 16
  tracker, Evidence row 13, for Inkling). Upstream expects Inkling to decode faster ("+13.1%" on its
  own card and settings) and to "give the tokens of 0.6.0". Record them; one session of the owner's
  traffic is not a bench, so do not call a difference a regression or a gain.

A launcher the owner has not served from when the plan closes is recorded `skipped` in its row,
with that reason, by the owner's decision.

**Commit**: `[basalt][P19][T3][boot] record the owner boots on v0.6.2`

### T4: Harvest and close

**File**: `context/distilled.md`, `context/high_level.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: dated superseding notes in `distilled.md` for every fact T2/T3 changed (the built
image, build time and size, model, flag and module counts, boot numbers), each tagged with how it
is known; `high_level.md`: the pin's rationale; `pitfalls.md`: anything that took more than one
attempt. Re-read each file after writing. Carry the tracker's Follow-ups to where they land. Then
`git mv` this plan and its tracker to `completed/` and mark SERIES done.

**Verify**: every finding the tracker mentions is found by `grep` in the file it names; the full gate.

**Commit**: `[basalt][P19][close] Basalt repin to v0.6.2: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `run-ink` | the words of the pack-format refusal and note | P0 |
| `README.md` | Status, Pins, tag names, the model count, the rollback lines, the Inkling pack lines | P1 |
| `Dockerfile`, `Dockerfile.dockerignore` | only if the build finds a reason; none expected | P1 |
| `context/plans/RULES.md` | gate snippets, only if a hook name moved or a phrase had to change; none expected | P1 |
| `context/plans/SERIES.md` | bookkeeping | P1 |
| `context/distilled.md`, `context/high_level.md` | harvest | P1 |

---

## Open Questions / Risks

1. **Risk: the working tree is dirty across the owner's build (T2 steps 1–4), in a worktree with two
   writers (Project Rule P1).** *Mitigation*: only `versions.env` is dirty (and `README.md` at step
   5), every handoff carries the `dirty:` line, and no `context/` or plan file is left uncommitted
   while the owner works.
2. **Risk: between the pin edit and the build, every launcher refuses** ("no image is labelled
   `ai.basalt.ref=9085245…`"). *Mitigation*: the running server is not affected; a restart before
   the build takes `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-111b050`.
3. **Risk: a model behaves differently at boot or under long prompts.** 507 commits: Inkling's
   decode windows, drafter and load plan changed, Flash-Next's prompt path and chunk ceiling, the
   expert tier's eviction settings for Hy4-flash. *Mitigation*: T3's boots; the v0.6.0 image stays
   on disk with 609 answered requests behind it for Inkling.
4. **Risk: `./run` and `./run-hy4` have not booted since v0.5.5 and v0.5.0**, and this is the third
   pin to move under them. A failure found at their next boot could come from any of three
   releases. *Mitigation*: named here and in the handoff; each older image is on disk to bisect by
   `IMAGE_OVERRIDE`.
5. **Risk: the image is published before it has booted.** The owner repins in order to build and
   publish, and gate 1–6 is model-free: it could not see Plan 16's Inkling failure. *Mitigation*:
   the handoff says "unproven until a boot"; the immutable tag names the commit; the moving tags
   are the owner's to move.
6. **Risk: more of the server answers without a key.** The request monitor (v0.6.0), and now sleep
   and wake, on a port bound to `0.0.0.0` with no `API_KEY` by default. *Mitigation*: none in this
   plan — it is the owner decision carried in Plan 16's Follow-ups; the README's `API_KEY` row is
   updated at T2.
7. **Risk: the built pin is unaudited, and Plan 09's row names `d3b7574`.** *Mitigation*: Follow-ups
   row; nothing in `context/audit/` claims to cover any pin since `dc047a7`.
8. **Question (deferred — goes to the audit plan): does the pin's tree equal GitHub's tree object
   for `v0.6.2`?** The tag object is in the clone and carries no signature (Key Facts).

---

## Verification Checklist

- [x] T1: on the old pack `./run-ink` refuses for real, reports in a dry run and notes under `IMAGE_OVERRIDE`, with words that name Basalt 0.6.0; gate step 4 passes with `RULES.md` unchanged *(2026-12-02, tracker Evidence row 4)*
- [x] T2: `image_for_pin` prints a tag whose `ai.basalt.ref` label is `9085245e027788e0a08a1d9465d73150b994c2d6` and whose `ai.basalt.patches` label names `0001-buffered-io-switch.patch:9749aedd8f99`; gate steps 5, 5b and 6 pass on it; step 5's negative control fires *(2026-12-02, tracker Evidence row 6)*
- [ ] T3: each boot's container names the `9085245` image and the pack; finished requests from each launcher are recorded in the tracker, or the launcher's row says `skipped` and why
- [ ] T4: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
