<!-- hands-plan:v1 2026-12-20 -->
# Plan 36 — Repin Basalt to `main` at `313e289` (v0.10.0 and 278 commits), re-fit both patches, and rebuild the image

> **Status**: in-progress
> **Created**: 2026-12-20
> **Depends on**: Plan 31 T5 (the pin `ae6bfba` this starts from, both patches in their 0.9.0 form); Plan 12 T1 (`patches/0001`); Plan 25 T4 (`patches/0003`, `scripts/loader-test`); Plan 01 (the image recipe, `./build`, the gate)
> **Goal**: `versions.env` pins Basalt `313e289439f9bcc60fe0eb03a5d9c71581c76e8c`; the image built from it carries both re-fitted patches, the full gate passes on it, and a launcher serves on it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: The owner asked for upstream `main` at `313e289` (2026-12-20), 278 commits past the v0.10.0 tag and past
today's pin `ae6bfba`. No flag our launchers pass was removed. Both patches need a context-only re-fit: upstream moved
the POSIX `DirectFile` out of `src/platform/direct_file.cpp` into a new `src/platform/direct_file_posix.cpp` (`0001`), and
`loader.cpp` gained `#include <utility>` and `loader_test.cpp` a `page_cache_policy()` case where our hunks anchor (`0003`).
The added and removed lines of both patches are unchanged.

**Deliverables**:
1. `versions.env` at `313e2894…`, both patches re-fitted, the owner's image, gate 1–6 with 2c and 5b on it, `README.md`.
2. An owner boot on the new image.
3. Changed facts harvested into `context/`.

**Estimated effort**: Small (the agent's work is done in one session; then the owner's build and a boot).

---

## Scope

**In**: `versions.env`, `patches/0001-buffered-io-switch.patch`, `patches/0003-load-in-file-order.patch`, `README.md`,
plan bookkeeping, `context/` harvest.
**Out**:
- New engine options: `--kv-disk DIR`, `--diag-tensor-link`, Qwen4 two-card tensor parallelism (`--gpu-mode tensor`).
  `EXTRA_ARGS` reaches them; a default is its own plan.
- Whether `BASALT_BUFFERED_IO=1` is still worth its default now that upstream's loader keeps the page cache on a load
  that fits in free RAM (`17ac51e`, `9ad5dae`). A finding for T3, not a change here.
- The open rows of earlier plans.

If a fix needs to cross this line, **stop** and record the blocker in the tracker.

---

## Context

The owner (2026-12-20): "Simple task .... repin to latest 313e289439f9bcc60fe0eb03a5d9c71581c76e8c". Plan 31, which
absorbed the last two `main` repins, is closed, so this is a new plan; it follows Plan 31 T1 (a repin with a re-fit).

### Pre-Identified Bug/Issue

Both patches fail a `--fuzz=0` dry run on a `git archive` export of `313e289`:

```
patches/0001: src/platform/direct_file.cpp  Hunk #1 FAILED at 718.   (file.cpp hunks fit with offsets 1, 34, 34)
patches/0003: src/core/loader.cpp           Hunk #1 FAILED at 14.    (hunks 2–10 fit with offsets 1–39)
              tests/core/loader_test.cpp    Hunk #1 FAILED at 609.   (hunk 2 fits, offset 19)
```

### Why one task for pin and patches

`./build`'s preflight runs `git apply --check` on every patch against the pin, so a pin without a fitting patch cannot
build, and a re-fitted patch does not fit the old pin. They move in one commit, as at Plans 28 and 31.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `313e289439f9bcc60fe0eb03a5d9c71581c76e8c`, `origin/main`'s tip on 2026-12-20; no tag; `git describe` `v0.10.0-278-g313e28943` | `git fetch origin` in `vendor/basalt`, `git describe --tags`, `git branch -r --contains` |
| Distance | 278 commits from `ae6bfba`; 500 files changed | `git log --oneline ae6bfba..313e289`, `git diff --shortstat` |
| Flags | none removed; `data/flags.toml` adds `--kv-disk` and `--diag-tensor-link` (`qwen4exp`) and rewords `--pool-spread`, `--seed`; `src/program/cli/arguments.cpp` unchanged; `serve/config.py` only names a flag of a model the build left out | `git diff` of those files; every `--word` in `run-*` and `lib/*.sh` looked up in the new `src/` and `serve/` (the five not found are docker, curl and hf options) |
| Packages | `pyproject.toml`: `pillow` 12.3.0 → 13.0.0, `pytest-timeout` added to `test`; `uv.lock` follows; the Dockerfile's `uv sync --locked` takes both | `git diff` of both |
| Build | `CMakeLists.txt` only adds `-mno-avx512f` to the lower-ISA file flags (`88f646f`); we build `-DBASALT_MODELS=all`, so `6844ddb` (a build that leaves a model out fails) does not touch us | `git diff -- CMakeLists.txt` |
| `0001`'s move | upstream split `direct_file.cpp` into a shared/Windows file and `direct_file_posix.cpp`; the read open is there, beside a new `impl_->writable = false;` line; it includes `basalt/platform/file.hpp`, so `buffered_io()` is in scope | the new file, lines 1–40 and 373–390 |
| Loader | upstream's `Loader::run` now picks `allow_direct` per run (page cache kept when free RAM covers the read plus host bytes plus a margin) and keys its file map by `(path, allow_direct)`; the patch's code calls neither `open` nor the map | `git diff -- src/core/loader.cpp`; `grep` in the fitted file |
| The re-fit | both patches applied to an export with `--fuzz=0`, the three rejected hunks fitted by hand, `diff -u` against a clean export; the new patches applied to a third export with `git apply --check` and `patch --fuzz=0` and `diff -r` equal to the hand fit. The `+`/`-` lines are the old patches' (order aside) | Evidence row 2 |

---

## Step-by-Step Tasks

### T1: Repin to `313e289` with both patches re-fitted; owner build; gate on the new image

**File**: `versions.env`, `patches/0001-buffered-io-switch.patch`, `patches/0003-load-in-file-order.patch`, `README.md`

**What to do**:
1. Agent (done at the plan commit, uncommitted): the pin and its comment, both patches, `README.md` § *Status* and the pin
   lines, `PREFLIGHT_ONLY=1 ./build`, `GPU=none scripts/loader-test`, gate 0–4.
2. **Owner**: `./build`.
3. Agent: image id and labels; the log's patch lines; `basalt --version`; gate 1–6 with 2c and 5b; the controls of 5
   and 5b; commit.

**Before/After**: `BASALT_SHA=ae6bfba0597210c7c5f9cf245736d908f9594a6f` → `BASALT_SHA=313e289439f9bcc60fe0eb03a5d9c71581c76e8c`;
`patches/0001` `464ef2bdd98a…` → `c5b322e36862…`; `patches/0003` `466a7bc5bb98…` → `52c59f2526ea…`.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'vendor/basalt at|patch fits|preflight ok'   # 313e2894…, clean; two patches; preflight ok
GPU=none scripts/loader-test | tail -2                                                # loader_test: ok, == exit:   0
docker image inspect iphands/basalt-blackwell:cu1343-sm120-313e289 --format '{{index .Config.Labels "ai.basalt.ref"}} {{index .Config.Labels "ai.basalt.patches"}}'
grep -nE 'patching|Hunk|FAILED|uv.lock pins' captures/build_*_313e289.log
EXTRA_ARGS=--no-such-flag <gate step 5>      # → FAIL(flags) --no-such-flag
EXTRA_ARGS='--ple-io disk' <gate step 5b>    # → FAIL(pack-flags) …
# + the full project gate 1–6 with 2c and 5b
```

**Expected observation**: confirmed by the label `313e2894…` with `0001-buffered-io-switch.patch:c5b322e36862` and
`0003-load-in-file-order.patch:52c59f2526ea`, both patches applied with no offset, `== .venv holds what uv.lock pins` in the
log, `flags ok`, `pack flags ok` for every launcher, `imports ok`, `server env ok`. Refuted by any `FAIL`, a build error,
or a 5b message other than the accepted one. If it cannot be fixed in scope, `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-ae6bfba`
stays the rollback.

**Commit**: `[basalt][P36][T1][pins] repin Basalt to main 313e289 (v0.10.0 and 278 commits), re-fit patches 0001 and 0003`

### T2: Owner boot on the new image

**What to do**: the owner boots a launcher (`./run-two` is the one running today); the agent reads the container
(`docker inspect`, `docker logs`, the engine log) and records the start line, file-order and buffered-io lines, and
request outcomes. `scripts/loader-test`'s card cases if the owner runs them with the GPU free.

**Expected observation**: every share loaded, `BASALT_BUFFERED_IO=1` and the file-order line in the log, requests `end=stop`.

**Commit**: `[basalt][P36][T2][boot] record the owner's boot on the 313e289 image`

### T3: Harvest and close

`context/distilled.md`: the `direct_file.cpp:384` reference (now `direct_file_posix.cpp`), what this repin needed,
upstream's page-cache policy beside `BASALT_BUFFERED_IO`. Then `git mv` to `completed/` and mark `SERIES.md`.

**Commit**: `[basalt][P36][close] …`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `patches/0001-buffered-io-switch.patch` | the `DirectFile` hunk moved to `direct_file_posix.cpp`, header note | P0 |
| `patches/0003-load-in-file-order.patch` | the include and test hunks re-anchored, header note | P0 |
| `README.md` | § *Status*, the pin and tag lines | P1 |

---

## Open Questions / Risks

1. **Risk: T1's files are dirty until the owner's build** (Project Rule P1), and until then every launcher stops with
   `no … image is labelled ai.basalt.ref=313e289…`. *Mitigation*: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-ae6bfba`
   boots the current image meanwhile and stays the rollback. The running `./run-two` containers are not touched.
2. **Question: does upstream's page-cache policy make the buffered-io default redundant?** With RAM to spare a load now
   goes through the page cache even without `BASALT_BUFFERED_IO=1`; the patch still covers loads that do not fit and the
   other `open_unbuffered` callers. *How we'll settle it*: T3 notes it; changing the default is its own plan.

---

## Verification Checklist

- [ ] T1: the image's `ai.basalt.ref` label is `313e289439f9bcc60fe0eb03a5d9c71581c76e8c` and `ai.basalt.patches` names `0001-buffered-io-switch.patch:c5b322e36862` and `0003-load-in-file-order.patch:52c59f2526ea`; gate 1–6 with 2c and 5b pass on it, with `server env ok`; the controls of 5 and 5b fail
- [ ] T2: a launcher on that image loads its pack with every share complete and serves requests `end=stop`
- [ ] T3: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
