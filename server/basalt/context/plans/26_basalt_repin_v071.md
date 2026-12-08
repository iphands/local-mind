# Plan 26 — Repin Basalt to v0.7.1 (`7f065b4`) and rebuild the image

> **Status**: in-progress
> **Created**: 2026-12-07
> **Depends on**: Plan 24 T1 (the pin `bf55f01` this starts from); Plan 12 T1 (`patches/0001`); Plan 25 T2 (`patches/0003`, which must fit the new pin); Plan 01 (the image recipe, `./build`, the gate)
> **Goal**: `versions.env` pins Basalt `7f065b4` (the `v0.7.1` tag commit), the image built from it carries `patches/0001` and `patches/0003` and passes the full gate, and the owner's launchers serve on it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Upstream tagged 0.7.1 on 2026-12-06, a patch release over 0.7.0. Move the pin to it, keep both
local patches, rebuild, and boot.

**Deliverables**:
1. `versions.env` at `7f065b409ba365db6a44ad12d9b7e2fac203439d`; the owner's image with `0001` and `0003`;
   gate 1–6 with 5b on it; `README.md` names the new pin.
2. The owner's boots on the new image, read from the running container.
3. Changed facts harvested into `context/`.

**Estimated effort**: Small (under 1 h of agent work; the owner's build and boots).

---

## Scope

**In**: `versions.env`, `README.md`, plan bookkeeping, `context/` harvest.
**Out**: new launcher defaults, including the new `--conversation-cache-eviction` (its default `lru` is the
old behaviour); re-downloading or re-splicing the Qwen4 pack for the new n-gram table (the owner's call; the
0.7.0 pack "still runs and gives the same speed"); Plan 25's measurements, which go on in Plan 25; the open
rows of earlier plans. If a fix needs to cross this line, **stop** and record the blocker in the tracker.

---

## Context

The owner (2026-12-07): "Lets repin to 0.7.1 now !! https://github.com/jesdga95/basalt/releases".

### Pre-Identified Bug/Issue

Today's pin is the 0.7.0 tag commit, and upstream has a newer tag:

```bash
grep BASALT_SHA versions.env    # at HEAD (8cba4e5)
git ls-remote --tags https://github.com/jesdga95/basalt.git | tail -4
```

```text
BASALT_SHA=bf55f01d0fcaa512f683524e24eaae744f4209d8
3f98e342ebb7e30eeae0b89f7cdc56f34e9729fd	refs/tags/v0.7.0
bf55f01d0fcaa512f683524e24eaae744f4209d8	refs/tags/v0.7.0^{}
8a33eaeaa1d5d9f6dfc299891c2e422ca084fbb2	refs/tags/v0.7.1
7f065b409ba365db6a44ad12d9b7e2fac203439d	refs/tags/v0.7.1^{}
```

What 0.7.1 fixes that touches this host (`[DOC]` `docs/changelog/0.7.1.md` at `7f065b4`): Inkling 2 Mini
answering "!!!!" with experts in RAM (#1535); a 64-request burst ending a Qwen4 engine (#1566); Flash-Next
reserving 7.3 GiB more page-locked RAM than 0.6.2 at start; a follow-up Inkling turn re-reading the whole
prompt after a thinking-off reply (#1551); slots on solo-window KV formats returning empty replies (#1568); a
code fence right behind `</think>` read as reasoning (#1499); Qwen4 decode and batch speed.

### Why the tag

Rejected: staying on 0.7.0 until 0.7.2 fixes the known Flash-Next issue below. 0.7.1 fixes regressions on
three of the four models this project serves, removes no flag, and both local patches fit, so the move is
cheap and the old image stays on disk as the rollback.

### Key Facts

`OLD` is `bf55f01`, `NEW` is `7f065b4`; read from `vendor/basalt` after `git fetch --tags origin`, 2026-12-07.

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `v0.7.1`, an annotated tag ("Basalt 0.7.1"), on `7f065b409ba365db6a44ad12d9b7e2fac203439d`, committed 2026-12-06 17:10:16 -0500; `CMakeLists.txt` says `VERSION 0.7.1` | `git cat-file -p v0.7.1`, `git log -1 --format=%ci v0.7.1`, `git show v0.7.1:CMakeLists.txt \| grep VERSION` |
| Distance | 133 commits; `OLD` is an ancestor; 232 files changed | `git rev-list --count bf55f01..v0.7.1`, `git merge-base --is-ancestor`, `git diff --shortstat` |
| Flags | "no flag or config key is removed or renamed"; one new, `--conversation-cache-eviction lru\|value` (default `lru`). `serve/config.py` adds no `add_argument`; `src/program/cli/arguments.cpp` only adds that flag's parse. Every flag the four launchers pass is named in `serve/` or `src/` at both pins | `[DOC]` changelog § *Upgrading*; `git diff OLD NEW -- serve/config.py src/program/cli/arguments.cpp`; a `git grep -F` of each launcher flag at both pins, 2026-12-07 |
| The build | `CMakeLists.txt`: version, one test target and a test's object list only; `cmake/engine_flags.cmake`: `qwen35moe` reads `qwen35`'s sources for `--list-flags`. No `find_package`, `REQUIRED` or option change | `git diff OLD NEW -- CMakeLists.txt cmake/` |
| `patches/0001` | fits: offsets only (+1, +26), as at v0.7.0 | `patch -p1 --fuzz=0 --dry-run` on an export of `v0.7.1`, 2026-12-07 |
| `patches/0003` | fits with no offset | the same |
| The patched files | `src/core/loader.cpp`, `tests/core/loader_test.cpp`, `include/basalt/platform/file.hpp`, `src/platform/direct_file.cpp`, `src/platform/file.cpp`: no change between the pins, so Plan 25's `loader_test` results carry over | `git diff --stat OLD NEW -- <those five>` prints nothing |
| Preflight | `vendor/basalt at 7f065b4…, clean`, `patch fits` for both, `Check complete, no warnings found`, tag `cu1343-sm120-7f065b4`, `preflight ok` | `PREFLIGHT_ONLY=1 ./build`, 2026-12-07 |
| Parser guard | gate step 2c on `NEW` with both patches: `parser ok (v0.7.1, 2 patches: pinned call, patched call, fence tests OK)` | step 2c with `GATE_2C_REV=v0.7.1`, 2026-12-07 |
| Known issue | "Qwen3.8-Flash-Next with experts in RAM decodes slower than on 0.6.2" (#1248, #1587), fixes planned for 0.7.2. `./run`'s Q6_K_XL pack is the one it could touch | `[DOC]` changelog § *Known issues* |

---

## Step-by-Step Tasks

### T1: Repin to `7f065b4`, owner build, gate on the new image

**File**: `versions.env`, `README.md`

**What to do**: 1. Agent: `BASALT_SHA` and its comment; `PREFLIGHT_ONLY=1 ./build`. The pin stays
uncommitted until the image exists (gate steps 5, 5b, 6 need one). 2. **Owner**: `./build`. 3. Agent: image
id, labels, the build log's patch lines; gate 1–6 with 5b; step 5's negative control; `README.md` (Status,
Pins, Build); commit.

**Before/After**: `BASALT_SHA=bf55f01d0fcaa512f683524e24eaae744f4209d8` →
`BASALT_SHA=7f065b409ba365db6a44ad12d9b7e2fac203439d`.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'patch fits|preflight ok'   # two patches, then preflight ok
docker image inspect iphands/basalt-blackwell:cu1343-sm120-7f065b4 --format '{{index .Config.Labels "ai.basalt.ref"}} {{index .Config.Labels "ai.basalt.patches"}}'
EXTRA_ARGS=--no-such-flag <gate step 5>      # → FAIL(flags) --no-such-flag
# + the full project gate 1–6 with 5b
```

**Expected observation**: confirmed by the label `7f065b40…` with `0001` and `0003`, `parser ok`,
`dry-run ok` with `load=file` and no patch note, `flags ok` (one more engine flag known than v0.7.0's 143,
for `--conversation-cache-eviction`, if `engine_flags_of` finds it), five `pack flags ok`, `imports ok`.
Refuted by any `FAIL`. If it cannot be fixed in scope, put the old `BASALT_SHA` back.

**Commit**: `[basalt][P26][T1][pins] repin Basalt to v0.7.1 (7f065b4)`

### T2: Owner boots on the new image

**File**: tracker Evidence (read from the owner's running container)

**What to do**: **Owner**: stop the server on `:8700`, boot a launcher on the new image and use it. Agent:
`docker inspect`, `docker logs`, `basalt --version` and the engine log, read-only. Each of `./run-qwen4`,
`./run`, `./run-ink`, `./run-hy4` is recorded when the owner uses it, or marked `skipped` with that reason
at close. Plan 25 T5's boots on this image count here too.

**Verify**: the container's image id is T1's and `--version` says `v0.7.1`; its start block and request
lines are read.

**Expected observation**: confirmed by a load with no error and requests ending `end=stop`. Refuted by a
failed load or failed requests. On `./run-ink`, 0.7.1 should make fewer slots than asked only if their
buffers do not fit (the start says how many). One session is no bench, so rates are only recorded.

**Commit**: `[basalt][P26][T2][boot] record the owner's boots on v0.7.1`

### T3: Harvest and close

**File**: `context/distilled.md`, `context/high_level.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: harvest what T1–T2 changed, re-read it, then move the plan and tracker to `completed/`.

**Verify**: every finding the tracker names is in the file it names; the full gate.

**Expected observation**: N/A — bookkeeping.

**Commit**: `[basalt][P26][close] Basalt repin to v0.7.1: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `README.md` | Status, Pins, Build | P1 |
| `context/plans/SERIES.md` | bookkeeping | P1 |

---

## Open Questions / Risks

1. **Risk: `versions.env` is dirty until the owner's build** (Project Rule P1), and until then every launcher
   stops with `no … image is labelled ai.basalt.ref=7f065b4…; run ./build first`. *Mitigation*: the build is
   the owner's next step; `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-bf55f01` boots the v0.7.0
   image (with `0003`) meanwhile, and stays the rollback.
2. **Risk: Plan 25's measurements straddle two engines.** *Mitigation*: the patched files are the same at
   both pins (Key Facts), so `scripts/loader-test` tests the same code; Plan 25 T5's boot rows name the image
   they ran on.
3. **Question: is `./run` (Flash-Next, Q6_K_XL from NFS) hit by the known slow decode with experts in RAM?**
   *How we'll settle it*: T2 records whether its start puts experts in RAM and its decode rates; a
   comparison against 0.6.2 is out of scope.

---

## Verification Checklist

- [ ] T1: the image's `ai.basalt.ref` label is `7f065b409ba365db6a44ad12d9b7e2fac203439d` and `ai.basalt.patches` names `0001` and `0003`; gate 1–6 with 5b pass on it; step 5's control fails
- [ ] T2: a launcher on that image (`--version` `v0.7.1`) loads its pack and serves requests `end=stop`; the other launchers are recorded or `skipped` with the reason
- [ ] T3: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: findings harvested into `context/` (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
