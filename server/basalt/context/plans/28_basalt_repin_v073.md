# Plan 28 — Repin Basalt to v0.7.3 (`fc721de`), re-fit `patches/0003`, and rebuild the image

> **Status**: in-progress
> **Created**: 2026-12-12
> **Depends on**: Plan 26 T1 (the pin `7f065b4` this starts from); Plan 12 T1 (`patches/0001`); Plan 25 T2 (`patches/0003`, which this re-fits) and T4 (`scripts/loader-test`); Plan 01 (the image recipe, `./build`, the gate)
> **Goal**: `versions.env` pins Basalt `fc721de` (the `v0.7.3` tag commit), `patches/0003` fits it and does what it did, the image built from it carries both patches and passes the full gate, and the owner's launchers serve on it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Upstream tagged 0.7.2 (2026-12-08) and 0.7.3 (2026-12-10). Move the pin to 0.7.3. Not a pin-only
repin: 0.7.2 reworked the loader's progress labels, so `patches/0003` no longer applies and is re-fitted.

**Deliverables**:
1. `versions.env` at `fc721dec25adfb0ea7fb1dcbc2bd05c6508599af`; `patches/0003` re-fitted, its host cases passing;
   the owner's image with `0001` and `0003`; gate 1–6 with 5b on it; `README.md` names the new pin.
2. The owner's boots on the new image, read from the running container, and the card cases of `loader_test`.
3. Changed facts harvested into `context/`.

**Estimated effort**: Small–Medium (2 h of agent work, most of it the patch; the owner's build and boots).

---

## Scope

**In**: `versions.env`, `patches/0003-load-in-file-order.patch`, `README.md`, plan bookkeeping, `context/` harvest.
**Out**:
- Every new flag: `--health-loading`, `--script-filter`, `--thinking-max-codeblocks`, the conversation cache's
  disk and prefault knobs, `--vision-exe`, `--drafter dmtp` (`./run-qwen4` keeps refusing a `DRAFTER` other than
  `mtp` or `dflash2`; `EXTRA_ARGS='--drafter dmtp'` reaches the engine, and needs a pack with a `dmtp` section).
- The new 8-bit Qwen4 pack (`Qwen4-35B-A3B-MXFP8.basalt`): a download and a launcher default, the owner's call.
- `docs/` in the image for the console's Salty (upstream's own Dockerfile does not ship it either).
- Launcher defaults and guards; Plan 25's measurements; the open rows of earlier plans.

If a fix needs to cross this line, **stop** and record the blocker in the tracker.

---

## Context

The owner (2026-12-12): "repin to 0.7.3".

### Pre-Identified Bug/Issue

Today's pin is the 0.7.1 tag commit, and upstream has two newer tags:

```bash
grep BASALT_SHA versions.env    # at HEAD (db2c424)
git ls-remote --tags https://github.com/jesdga95/basalt.git | tail -4
```

```text
BASALT_SHA=7f065b409ba365db6a44ad12d9b7e2fac203439d
a8e988c6af9fda55c7523121939009d3ec6c7980	refs/tags/v0.7.2
c696074aa19b348df8efcdf2ce5da31f3a61293e	refs/tags/v0.7.2^{}
d569c5ced7a43baa8f12f4cbddf7a01e9a1a8718	refs/tags/v0.7.3
fc721dec25adfb0ea7fb1dcbc2bd05c6508599af	refs/tags/v0.7.3^{}
```

`patches/0003` (sha256 `6b554c665eb3…`, the form Plans 25 and 26 built) does not fit the new tag. On an
export of `v0.7.3`'s five patched files, `patch -p1 --fuzz=0 --dry-run`, 2026-12-12:

```text
== 0001-buffered-io-switch.patch
checking file include/basalt/platform/file.hpp
checking file src/platform/direct_file.cpp
checking file src/platform/file.cpp
Hunk #2 succeeded at 31 (offset 1 line).
Hunk #3 succeeded at 400 (offset 33 lines).
Hunk #4 succeeded at 410 (offset 33 lines).
exit=0
== 0003-load-in-file-order.patch
checking file src/core/loader.cpp
Hunk #2 succeeded at 301 (offset 8 lines).
Hunk #3 succeeded at 488 (offset 26 lines).
Hunk #4 succeeded at 611 (offset 31 lines).
Hunk #5 FAILED at 637.
Hunk #6 succeeded at 731 (offset 42 lines).
Hunk #7 succeeded at 830 (offset 43 lines).
1 out of 7 hunks FAILED
checking file tests/core/loader_test.cpp
Hunk #1 FAILED at 814.
Hunk #2 FAILED at 834.
2 out of 2 hunks FAILED
exit=1
```

### What the two releases change on this host

`[DOC]` `docs/changelog/0.7.2.md` and `0.7.3.md` at `fc721de`.

- **`--max-running` defaults to 1 on every model** (0.7.2). Every launcher passes it (3, 1, 1, 4, 6), so nothing
  changes here; a bare `basalt serve` would serve one request at a time.
- **Qwen4-35B-A3B** (what `./run-qwen4` serves): faster decode at long context; prompt reads in chunks of 8,192
  rows so other slots keep decoding (0.7.2); short prompts join the running slots' windows; NVFP4 K/V on the
  tensor cores (0.7.3); a new 8-bit pack; `--drafter dmtp`.
- **Flash-Next with experts in RAM** (`./run`'s Q6_K_XL pack): the lone-request slowdown #1248 is fixed; known
  issue #1587 is "narrowed, not closed" (about 1 ms of a 43 ms verify window against 0.6.2).
- **Parked conversations are page-locked** where the OS allows (0.7.3): "reclaim falls on the model's page cache
  and a cold prefill may wait on the disk a little longer".
- **Inkling 2 Mini**: expert placement is replanned when the start's KV budget falls short. **Hy4-flash**:
  tensor-core attention and indexer; FP8 prompt attend in fp32.
- **`basalt-probe` goes in the next release.** Nothing in this project calls it (`git grep basalt-probe`, 0 hits
  outside `context/`).

### Why re-fit the patch and move in one task

Rejected: 0.7.2 as a stop on the way (the same re-fit, one release short). Rejected: dropping `0003` for this
pin. It is why the start reads a pack from NFS at hundreds of MB/s and not ~70 (Plan 25; Plan 26 tracker,
Evidence row 6: 21.3 GB in 48 s), and every launcher turns it on. The pin and the patch move in one commit:
`./build`'s preflight (gate step 3) fails on a patch that does not fit the pin, in either order.

### What changed under `patches/0003`, and the re-fit

At 0.7.2 a `LoadItem` can name a part of the start's total (`part`, for example `n-gram table`), and
`Loader::run` labels the bar with the part of the furthest host read taken (`host_label`) where it said `ram`.
Three places in the new code assume, as the old code did, that round 0 holds the cards' reads first and the
host reads after them. In file order that does not hold, so the re-fit asks the task, as the patch already did
for the card bookkeeping:

| Upstream at `fc721de` | In the re-fitted patch | In the plan's order |
|---|---|---|
| `card_left` counts the first `device_tasks` tasks | counts every task with a card destination (the old hunk 5, on the moved lines) | the same list |
| the stages list reads the host parts from `rounds[0][device_tasks..]` | reads them from `host_reads`, the host reads as the plan queued them | the same tasks in the same order |
| `ram_next` starts at `device_tasks`; `host_label(ti)` fires when `ti >= device_tasks` | `ram_next` starts at the first host read of the queue (`host_first`); a host read is `it.dev == nullptr`; in file order `ram_next` holds the furthest host read taken, which `device_done` labels | `host_first == device_tasks`, and `ti >= device_tasks` is `it.dev == nullptr` |

The other hunks are the v0.7.0 form's on moved lines. The test's `file_order()` is unchanged; `main()` now calls
it **before** `cards_first()`, not after: `cards_first` announces a start's total, and on a card the host runs of
`file_order` behind it would count against that total (a `placed more than the announced total` warning into the
redirected stderr; an `assert` in a debug build). The old order was never run on a card (Plan 25 T4's open half).

### Key Facts

`OLD` is `7f065b4`, `NEW` is `fc721de` (`v0.7.3`); read from `vendor/basalt` after `git fetch --tags origin`, 2026-12-12.

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `v0.7.3`, an annotated tag ("Basalt 0.7.3"), on `fc721dec25adfb0ea7fb1dcbc2bd05c6508599af`, committed 2026-12-10 20:39:23 -0500; `CMakeLists.txt` says `VERSION 0.7.3` | `git cat-file -p v0.7.3`, `git log -1 --format=%ci v0.7.3`, `git show v0.7.3:CMakeLists.txt \| grep VERSION` |
| Distance | 653 commits (443 to `v0.7.2`); `OLD` is an ancestor; 834 files changed | `git rev-list --count 7f065b4..v0.7.3`, `git merge-base --is-ancestor`, `git diff --shortstat` |
| Flags | Both changelogs: "No flag or config key is removed or renamed". `serve/config.py` adds `--vision-exe`, `--media-cache`, `--thinking-max-codeblocks`, `--health-loading` and removes no `add_argument`. Each of the 19 flag names the five launcher modes pass is in `serve/` or `src/` at both pins, with the same count of quoted matches but for `--port` (7, then 9) | `[DOC]` § *Upgrading* ×2; `git diff OLD NEW -- serve/config.py`; a `git grep -c -F` of each name at both pins, 2026-12-12 |
| Per-model rules behind launcher guards | `--kv` for Hy4-flash (`fp16`, `fp8`, `f32`) and Inkling (`fp16`, `fp8`, `int8`, `nvfp4`): no line changed between the pins. `--drafter` for `qwen4exp`: `mtp`, `dflash2`, and now `dmtp` | `git diff OLD NEW -- src/models/{inkling2,hy4flash}/adapter.cpp`; `src/models/qwen4exp/flags.cpp:82-86` at `NEW` |
| The build | `CMakeLists.txt`: the version becomes a generated header; qwen4exp serve sources renamed; many new test targets (not built: `BUILD_TESTING=OFF`). **New build step**: when `cuobjdump` is found in the toolkit's `bin`, `cmake/check_kernel_stack.cmake` runs `cuobjdump -res-usage` over 15 kernel archives and writes a header `model_qwen4exp` compiles against; it stops the build on an archive with no `STACK:` line. No new `find_package … REQUIRED`; `Python3` is looked for `QUIET`, for tests | `git diff OLD NEW -- CMakeLists.txt cmake/` |
| `cuobjdump` in the build stage | present, with `-res-usage`: `/usr/local/cuda/bin/cuobjdump` in the pinned devel image | `docker run --rm --network none --entrypoint sh $CUDA_DEVEL_IMAGE -c 'ls -l /usr/local/cuda/bin/cuobjdump; cuobjdump --help'`, 2026-12-12 |
| The runtime stage | `requirements.txt`: no change. FFmpeg ABI row (`include/basalt/vision/ffmpeg_abi.hpp`, `src/vision/ffmpeg_api.cpp`): no change; upstream's own Dockerfile now installs the same four libs ours does (Plan 22). Upstream's image copies what ours copies: `bin`, `serve`, `tools`, `data`, `requirements.txt`, the licences | `git diff OLD NEW -- requirements.txt <the two FFmpeg files> Dockerfile`; `git show NEW:Dockerfile` |
| `patches/0001` | fits: offsets only (+1, +33, +33). `file.hpp` and `file.cpp` changed between the pins (a comment; `absolute_path`), not at its hunks | the dry run above; `git diff OLD NEW -- include/basalt/platform/file.hpp src/platform/file.cpp` |
| `patches/0003`, re-fitted | sha256 `50d67a10f116…`, 2 files, 12 hunks. After `0001` on a fresh export of `NEW` it applies with no offset or fuzz and gives the tested files byte for byte | the Dockerfile's loop by hand (`patch -p1 --fuzz=0`), `cmp`, 2026-12-12 |
| Its host cases | `loader_test` from `NEW` with both patches: build exit 0, 0 warning lines, `loader_test: ok` (`no CUDA device, the device cases are not run`) | `GPU=none scripts/loader-test`, 2026-12-12 (g++ 16.2.1, `nvcc` 13.4.92) |
| Preflight | `vendor/basalt at fc721dec…, clean`, `patch fits` for both, `Check complete, no warnings found`, tag `cu1343-sm120-fc721de`, `preflight ok` | `PREFLIGHT_ONLY=1 ./build`, 2026-12-12 |
| Parser guard | gate step 2c on `NEW`: `parser ok (v0.7.3, 2 patches: pinned call, patched call, fence tests OK)`; its control on `fb5945a` fails | step 2c with `GATE_2C_REV=v0.7.3`, then `GATE_2C_REV=fb5945a`, 2026-12-12 |
| Start timeout | still `ENGINE_READY_S = 900.0` (now `serve/engine/process.py:148`) | `grep -n ENGINE_READY_S` at `NEW` |

### Rejected Claims

- **"`0003` only needs its line numbers moved."** Six of its seven `loader.cpp` hunks do. The seventh fails on
  moved context, and behind it upstream's new label code reads the queue by position; left alone, file order
  would label the bar from whatever task sits at index `device_tasks`, and list stages for the wrong tasks.
  Do NOT re-fit by offsets alone.
- **"The Inkling `KV must be fp16 or fp8` guard is stale because 0.7.3's community preset passes `--kv int8`."**
  The engine took `int8` for Inkling at `7f065b4` too; the guard is this project's narrower choice (Plan 14),
  not an engine rule that moved.

---

## Step-by-Step Tasks

### T1: Repin to `fc721de` with `patches/0003` re-fitted, owner build, gate on the new image

**File**: `versions.env`, `patches/0003-load-in-file-order.patch`, `README.md`

**What to do**:
1. Agent: `BASALT_SHA` and its comment; the re-fitted patch; `PREFLIGHT_ONLY=1 ./build`;
   `GPU=none scripts/loader-test`. Both files stay uncommitted until the image exists (gate steps 5, 5b and 6
   need one).
2. **Owner**: `./build`.
3. Agent: image id, labels, the build log's patch lines and its kernel-stack line; gate 1–6 with 5b; step 5's
   negative control; `README.md` (Status, Pins, Build: the pin, the tag, the patch paragraph); commit.

**Before/After**: `BASALT_SHA=7f065b409ba365db6a44ad12d9b7e2fac203439d` →
`BASALT_SHA=fc721dec25adfb0ea7fb1dcbc2bd05c6508599af`; `patches/0003` `6b554c665eb3…` → `50d67a10f116…`.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'patch fits|preflight ok'   # two patches, then preflight ok
GPU=none scripts/loader-test | tail -2                              # loader_test: ok, == exit:   0
docker image inspect iphands/basalt-blackwell:cu1343-sm120-fc721de --format '{{index .Config.Labels "ai.basalt.ref"}} {{index .Config.Labels "ai.basalt.patches"}}'
grep -n 'applying\|FAILED\|kernel stack' captures/build_*_fc721de.log
EXTRA_ARGS=--no-such-flag <gate step 5>      # → FAIL(flags) --no-such-flag
# + the full project gate 1–6 with 5b
```

**Expected observation**: confirmed by the label `fc721dec…` with `0001` and `0003:50d67a10f116`, both patches
applied with no fuzz, `basalt --version` → `v0.7.3`, `parser ok`, `dry-run ok` with `load=file` and no patch
note, `flags ok`, five `pack flags ok`, `imports ok`. Refuted by any `FAIL`, by a compile error in `loader.cpp`
under the image's g++ 13, or by the build stopping in `check_kernel_stack.cmake`. If it cannot be fixed in
scope, put the old `BASALT_SHA` and the old patch back (`git diff` shows both).

**Commit**: `[basalt][P28][T1][pins] repin Basalt to v0.7.3 (fc721de) with patches/0003 re-fitted`

### T2: Owner boots on the new image; the card cases of `loader_test`

**File**: tracker Evidence (read from the owner's running container and his paste)

**What to do**: **Owner**: stop the server on `:8700`, then `scripts/loader-test` (the card cases need the GPU;
seconds), then boot a launcher on the new image and use it. Agent: `docker inspect`, `docker logs`,
`basalt --version` and the engine log, read-only. Each of `./run-qwen4`, `./run`, `./run-ink`, `./run-hy4` is
recorded when the owner uses it, or marked `skipped` with that reason at close. The card run also settles
Plan 25 T4's open half.

**Verify**: the container's image id is T1's and `--version` says `v0.7.3`; its start block and request lines
are read; the engine log's `load:` lines are read for the labels.

**Expected observation** *(written before the boot)*:
- **Confirms if**: `loader_test: ok` with no `no CUDA device` line; a load with no error; the engine log has
  `BASALT_LOAD_ORDER=file`, a `file order:` line, `load: stages cuda0, …` naming each part once, `load: into
  cuda0` before the weights move and an `into` of a host part once the card's share is placed; every `load: share`
  reaches its total; requests end `end=stop`.
- **Refutes if**: `file order: the ram bytes lower in the file are read before the card's` or `cards first: …`
  fails; a `placed more than` / `less than the announced total` warning; a share that never completes; a failed
  load or failed requests.
- **Within noise**: load seconds against the v0.7.1 boots (NFS cache state differs); one session is no bench.

**Commit**: `[basalt][P28][T2][boot] record the owner's boots on v0.7.3`

### T3: Harvest and close

**File**: `context/distilled.md`, `context/high_level.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: harvest what T1–T2 changed (the `--max-running` default; the loader's named parts and what
they cost a carried patch; the build's kernel-stack step), re-read it, then move the plan and tracker to
`completed/`.

**Verify**: every finding the tracker names is in the file it names; the full gate.

**Expected observation**: N/A — bookkeeping.

**Commit**: `[basalt][P28][close] Basalt repin to v0.7.3: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `patches/0003-load-in-file-order.patch` | re-fitted to `fc721de` | P0 |
| `README.md` | Status, Pins, Build | P1 |
| `context/plans/SERIES.md` | bookkeeping | P1 |

---

## Open Questions / Risks

1. **Risk: `versions.env` and `patches/0003` are dirty until the owner's build** (Project Rule P1), and until then
   every launcher stops with `no … image is labelled ai.basalt.ref=fc721de…; run ./build first`. *Mitigation*:
   the build is the owner's next step; `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-7f065b4` boots the
   v0.7.1 image meanwhile, and stays the rollback. The running container is not touched.
2. **Risk: the re-fitted label code has only run without a card.** The host cases pass; the card case
   (`file order: the ram bytes lower in the file are read before the card's`) and a real start's `into` lines
   have not been seen. *Mitigation*: the labels are the bar's text, not what is read or where it lands: the
   bytes, counts and shares do not depend on them. T2's card run and boot show them. `LOAD_ORDER=plan` is
   upstream's code path per boot.
3. ~~**Risk: the build's new kernel-stack step fails in our image** (a `cuobjdump` that prints no `STACK:` line
   for an archive stops the build). *Mitigation*: it is upstream's own step with the toolkit upstream builds
   on; if it fails, the log names the archive. It cannot be tried without the full build, which is the owner's.~~
   RESOLVED (T1): it ran in the owner's build, `Largest kernel stack is 768 bytes (limit 768)` (tracker Evidence row 8).
4. **Risk: the image's g++ 13 reads the re-fit differently from the host's g++ 16.** *Mitigation*: the build
   compiles `loader.cpp` (T1 reads its line in the log); the added code uses nothing newer than the v0.7.0 form
   did, apart from one `compare_exchange_weak` loop. RESOLVED (T1) as far as compiling goes: `[142/571] Building
   CXX object …/loader.cpp.o`, no warning in it; what it does on a card is risk 2.
5. **Question: do the other three launchers still serve?** By their engine logs, `./run-ink` last served on
   v0.6.2 (2026-12-03), `./run` last started on v0.7.0 (2026-12-07: the 900 s timeout of Plan 25 and two shorter
   starts) and `./run-hy4` on v0.5.0 (2026-11-20). *How we'll settle it*: T2, as the owner uses them; gate step
   5b checks each one's flags against its pack on the new image without loading.

---

## Verification Checklist

- [x] T1 *(2026-12-12, tracker Evidence rows 8–10)*: the image's `ai.basalt.ref` label is `fc721dec25adfb0ea7fb1dcbc2bd05c6508599af` and `ai.basalt.patches` names `0001` and `0003-load-in-file-order.patch:50d67a10f116`; gate 1–6 with 5b pass on it; step 5's control fails
- [ ] T2: `scripts/loader-test` on the card prints `loader_test: ok` with no `no CUDA device` line
- [ ] T2: a launcher on that image (`--version` `v0.7.3`) loads its pack in file order with every share complete and serves requests `end=stop`; the other launchers are recorded or `skipped` with the reason
- [ ] T3: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: findings harvested into `context/` (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
