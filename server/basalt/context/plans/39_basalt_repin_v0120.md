# Plan 39 — Repin Basalt to `main` at `d73479e` (v0.12.0 and 2 commits), re-fit both patches, and rebuild the image

> **Status**: in-progress
> **Created**: 2026-12-28
> **Depends on**: Plan 37 T1 (the pin `14a54d7` this starts from); Plan 12 T1 (`patches/0001`); Plan 25 T4 (`patches/0003`, `scripts/loader-test`)
> **Goal**: `versions.env` pins Basalt `d73479ec08ea8940885b5a36d9fb5733a689ffe3`; the image built from it carries both patches, the full gate passes on it, and a launcher serves on it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: The owner asked for the latest `main`, needed for Hy4.1-flash (Plan 40). 1145 commits past v0.11.0. No flag a launcher passes is
gone; both patches needed a re-fit.

**Deliverables**:
1. `versions.env` at `d73479ec…`, both patches re-fitted, the owner's image, gate 1–6 with 2c and 5b on it, `README.md`.
2. An owner boot on the new image.
3. Changed facts harvested into `context/`.

**Estimated effort**: Small (one agent session; then the owner's build and a boot).

---

## Scope

**In**: `versions.env`, `patches/`, one `Dockerfile` comment, `README.md`, plan bookkeeping, `context/` harvest.
**Out**: LoRA adapters (`--adapter`), `--kv-resident`, `--terse`; shipping `docs/` in the image (the web console's docs search reads it, and
our image has never had it); the open rows of earlier plans. If a fix needs to cross this line, **stop** and record the blocker.

---

## Context

The owner (2026-12-28): "repin to latest master", then "Do the repin FIRST I will build while you write the new run script".

### Pre-Identified Bug/Issue

At `d73479e`, `patch -p1 --fuzz=0 --dry-run` of the patches as Plan 37 left them:

```text
checking file src/platform/direct_file_posix.cpp
Hunk #1 FAILED at 374.
checking file src/platform/file.cpp
Hunk #1 FAILED at 7.
Hunk #2 FAILED at 30.
checking file src/core/loader.cpp
Hunk #1 FAILED at 14.
checking file tests/core/loader_test.cpp
Hunk #1 FAILED at 627.
```

### Why the patches keep their design

`0001`: upstream's `DirectFile::open` now takes a `FileCache` mode with a buffered path of its own, so the hunk is one condition in front of
it. *Rejected*: a flag in place of the patch; upstream's mode is the caller's choice in code, and `open_unbuffered()` has none.
`0003`: only its includes and its test's place moved.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `d73479ec08ea8940885b5a36d9fb5733a689ffe3`, `main` on 2026-12-28; the v0.12.0 tag (`09a63c28`) and two commits of community results; `14a54d7` is its ancestor | `git ls-remote`, `git describe --tags`, `git merge-base --is-ancestor`, 2026-12-28 |
| Distance | 1145 commits; 2299 files, +186791 −46316 | `git log --oneline 14a54d7..d73479e`, `git diff --shortstat` |
| Flags | the engine and server table lost none and gained `log-colors` and `terse`; the changelog names five removed control vector flags, which no launcher passes | a parse of `data/flags.toml` at both pins; `docs/changelog/0.12.0.md` § *Upgrading* |
| Models | `-DBASALT_MODELS=all` leaves out Qwen3.6-35B-A3B (`qwen35moe`), now deprecated; no launcher serves it | `cmake/models.cmake` |
| Changed defaults | Hy4-flash keeps 512 MiB of VRAM free, not 1536; the number of CPU workers can differ | § *Upgrading* |
| Changed output | greedy replies can differ in wording from v0.11.0 | § *Upgrading* |
| Build inputs | `cmake/python_env.cmake` unchanged; `uv.lock` gains `jsonschema` for tests; the FFmpeg release-6 row is unchanged | `git diff` of those paths |
| Loader | a RAM read can wait for its layer's memory (`HostSpan`). A thread of its own backs the layers in order and waits for no read, so `0003`'s order cannot block it | `src/core/expert_tier_ram.cpp`, `include/basalt/core/loader.hpp` |

---

## Step-by-Step Tasks

### T1: Repin, re-fit both patches; owner build; gate on the new image

**File**: `versions.env`, `patches/0001-buffered-io-switch.patch`, `patches/0003-load-in-file-order.patch`, `Dockerfile`, `README.md`

**What to do**: agent: the pin, the patches, preflight, `GPU=none scripts/loader-test`. **Owner**: `./build`. Agent: labels, version, the full gate, commit.

**Before/After**: `BASALT_SHA=14a54d72362ff3c92d15acc19fd3054cf20bc3b6` → `BASALT_SHA=d73479ec08ea8940885b5a36d9fb5733a689ffe3`.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | tail -1                    # preflight ok
GPU=none scripts/loader-test | tail -2                     # loader_test: ok, == exit:   0
docker image inspect iphands/basalt-blackwell:cu1343-sm120-d73479e --format '{{index .Config.Labels "ai.basalt.ref"}} {{index .Config.Labels "ai.basalt.patches"}}'
docker run --rm --network none iphands/basalt-blackwell:cu1343-sm120-d73479e --version    # v0.12.0
# + the full project gate 1–6 with 2c and 5b
```

**Expected observation**: the label holds the new pin and both patches at their new hashes; no `FAIL` in the gate. If it cannot be fixed in scope,
`IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-14a54d7` stays the rollback.

**Commit**: `[basalt][P39][T1][pins] repin Basalt to main d73479e (v0.12.0 and 2 commits), re-fit patches 0001 and 0003`

### T2: Owner boot on the new image

**File**: the tracker's Evidence

**What to do**: the owner boots a launcher; the agent reads the container and its log.

**Verify**: `docker inspect basalt --format '{{.Image}}'` is T1's image; the buffered-io and file-order lines are in the log; then the project gate.

**Expected observation**: weights loaded, requests `end=stop`. Refuted by a load error or requests that end in an error.

**Commit**: `[basalt][P39][T2][boot] record the owner's boot on the d73479e image`

### T3: Harvest and close

**File**: `context/distilled.md`, `context/plans/SERIES.md`

**What to do**: what this repin needed: `DirectFile::open`'s cache mode, `HostSpan` beside `0003`, the deprecated-model rule. Then Rule C.

**Verify**: re-read each entry after writing it; then the project gate.

**Commit**: `[basalt][P39][close] Basalt repin to d73479e: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `patches/*.patch` | re-fitted | P0 |
| `README.md` | § *Status*, the pin and tag lines | P1 |

---

## Open Questions / Risks

1. **Risk: T1's files are dirty until the owner's build** (Project Rule P1). *Mitigation*: the plan is committed first; T1 lands when its gate passes.
2. **Risk: `0003`'s card path is proven host-only.** *Mitigation*: T2's boot loads through it.
3. **Risk: file order makes readers wait on `HostSpan` while the backing thread catches up.** Slower at worst. *How we'll settle it*: T2's load time.

---

## Verification Checklist

- [ ] T1: the image's labels name `d73479ec…` and both patches at their new hashes, `--version` says `v0.12.0`, gate 1–6 with 2c and 5b pass on it
- [ ] T2: a launcher on that image loads its pack and serves requests `end=stop`
- [ ] T3: each harvested fact is in the file the tracker names, re-read after writing (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
