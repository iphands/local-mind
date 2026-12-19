# Plan 31 — Repin Basalt to v0.9.0 (`e013a79`), re-fit `patches/0001` and `patches/0003`, and rebuild the image

> **Status**: done
> **Created**: 2026-12-18
> **Revised**: 2026-12-18 — T4 added: the owner asked for `main` at `0a44663` (v0.9.0 and 45 commits). T2's boots move to its image
> **Revised**: 2026-12-19 — T5 added: the owner asked for `main` at `ae6bfba` (the v0.10.0 tag and two commits). T2's remaining boots and `loader-test` move to its image
> **Depends on**: Plan 29 T2 (the pin `bb70ebe` this starts from, the Dockerfile's venv from `uv.lock`, gate steps 2c, 5b, 6); Plan 12 T1 (`patches/0001`); Plan 25 T4 (`patches/0003`, `scripts/loader-test`); Plan 01 (the image recipe, `./build`, the gate)
> **Goal**: `versions.env` pins Basalt `e013a79` (the `v0.9.0` tag commit), then (T4) `0a44663` (`main`, v0.9.0 and 45 commits), then (T5) `ae6bfba` (`main`, v0.10.0 and 2 commits); the image built from each carries both re-fitted patches, the full gate passes on it, and the owner's launchers serve on the last one.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Upstream tagged 0.9.0 on 2026-12-18. The pin moves and both patches need re-fitting: one `#include` in
`0001` and one test line in `0003`. Nothing else here changes: no flag our launchers pass was removed, `pyproject.toml`
and `uv.lock` are the same, and every gate step reads the new engine as it read v0.8.0.

**Deliverables**:
1. `versions.env` at `e013a79b3a598630784c716f058a0db1185e9f2e`, `patches/0001` and `patches/0003` re-fitted, the owner's
   image, gate 1–6 with 2c and 5b on it, `README.md`.
2. The owner's boots on the new image and the card cases of `loader_test`.
3. Changed facts harvested into `context/`.

**Estimated effort**: Small (the agent's work is done in one session; then the owner's build and boots).

---

## Scope

**In**: `versions.env`, `patches/0001-buffered-io-switch.patch`, `patches/0003-load-in-file-order.patch`, `README.md`,
plan bookkeeping, `context/` harvest.
**Out**:
- Launcher defaults and new options: `--conversation-idle-seconds`, `--pool-spread`, `--no-prompt-split`,
  `--draft-vocab` on Qwen4. `EXTRA_ARGS` reaches them; a default is its own plan.
- Upstream's container changes (uid 1000 user `basalt`, read-only root, bytecode compiled at build): those are in
  upstream's `Dockerfile`, which this project does not use. Ours already runs as `1000:1000`.
- Mistral 5 Nano (no pack here, no launcher). *(Revised: Plan 32 made `./run-m5`; T4's pin is in for its engine fixes, the
  launcher stays Plan 32's.)*
- The open rows of earlier plans.

If a fix needs to cross this line, **stop** and record the blocker in the tracker.

---

## Context

The owner (2026-12-18): "repin to 0.9.0".

### Pre-Identified Bug/Issue

Today's pin is the 0.8.0 tag commit; upstream has a newer tag:

```bash
grep BASALT_SHA versions.env    # at 5797f1f
git ls-remote --tags https://github.com/jesdga95/basalt.git | tail -2
```

```text
BASALT_SHA=bb70ebecd4fa0a0413aceaa42922f36b3fe810b7
0f99fbc9aa78df3a174b95467ab18de3f814bc82	refs/tags/v0.9.0
e013a79b3a598630784c716f058a0db1185e9f2e	refs/tags/v0.9.0^{}
```

Both patches on an export of `v0.9.0`, `patch -p1 --fuzz=0 --dry-run`:

```text
== patches/0001-buffered-io-switch.patch 9749aedd8f99
checking file src/platform/file.cpp
Hunk #1 FAILED at 7.
1 out of 4 hunks FAILED
exit 1
== patches/0003-load-in-file-order.patch 564b3165b3dd
checking file tests/core/loader_test.cpp
Hunk #2 FAILED at 748.
1 out of 2 hunks FAILED
exit 1
```

### What changed upstream, and what each needs here

| Change upstream | What it touches here | What this plan does |
|---|---|---|
| `src/platform/file.cpp` includes `<cstdlib>` (for `temp_dir()` reading `$TMPDIR`, #2851) | `0001`'s first hunk adds `<cstdio>`, `<cstdlib>`, `<cstring>` on the old include list | the hunk adds `<cstdio>` and `<cstring>` around upstream's `<cstdlib>`; every other line of the patch is the same |
| `loader_test.cpp`'s `main()` calls a new device case, `preallocated_staging(f)`, before `cards_first(f)` | `0003`'s test hunk inserts `file_order(f)` on the old context | `file_order(f)` goes after `preallocated_staging(f)`, still before `cards_first(f)` as its comment requires |
| `Loader::preallocate_staging()` (new, called from `src/model/start.cpp`) sizes staging for `impl_->threads` workers | `0003` sets that count from `BASALT_LOAD_THREADS` at construction (`load_threads()`); its file-order run takes `min(threads, reads)` workers | nothing: the preallocated staging covers every worker the file-order run starts |
| The start line prints `verify-window=` where it printed `spec=` | earlier trackers quote `spec=8`; no launcher or gate step reads it | nothing; T2's record quotes the new word |
| `--gpu-plan`: with the flag the start makes the plan without the pack's tokens (`src/program/cli/startup.cpp`); `select_gpus` still writes `gpu 0: CUDA sees 0 of the 1 GPUs chosen` (`src/program/cli/gpu.cpp`) | gate step 5b takes that message, word for word, as a pass | nothing; T1 runs step 5b on the image, with a control |
| `serve/doctor.py`: an *externally managed* Python (PEP 668, outside a venv) is checked for missing packages only | gate step 6 and the Dockerfile's check run on `/opt/basalt/.venv`, a venv: same check as before | nothing |
| Upstream's `Dockerfile` adds a uid-1000 user `basalt`, a read-only root, bytecode compiled at build | not ours: our `Dockerfile` is our own recipe | out of scope |

### Why one task for pin and patches

`./build`'s preflight refuses a patch that does not fit the pin, so neither moves without the other (as in Plans 28
and 29). The edits stay uncommitted until the owner's `./build` has made the image, because gate steps 5, 5b and 6
need one. Rejected: dropping `0001` because upstream now has a `$TMPDIR` path. That path is for scratch files; the
patch is about reading the pack through the OS cache (`BASALT_BUFFERED_IO=1`), which upstream still has no switch for.

### For the owner: what 0.9.0 gives the launchers here

- **`./run` (Flash-Next) and `./run-deepseek`**: the page-locked RAM copy of the experts is no longer capped at 45 % of
  RAM on native Linux (#2813, #2795). Upstream measured a 24K prompt read at 5,334 tok/s on 0.8.0 against 10,505 on 0.7.3
  (one 5090, Flash-Next experts in RAM, 96 GB host) and decode 14 % slower; 0.9.0 plans the copy as 0.7.3 did. The DeepSeek
  boot of 2026-12-16 held 51.3 GiB of experts in RAM (Plan 30 tracker).
- **`./run-qwen4`**: long agent conversations resume from their held state at any length (past 131,072 tokens 0.8.0 read the
  conversation again); after tool calls the next user turn stays on its slot (8 of 8 conversations against 4 of 8);
  batched MTP drafting does only the work the window takes; a long prompt read gives way to short requests every 65,536
  tokens; prompt tiles past 32,768 cells change their summation order back, so **long greedy output may differ from 0.8.0**.
- **New, not defaults**: `--conversation-idle-seconds S` moves a conversation idle for S seconds out of VRAM (the default 0
  keeps it). An idle conversation now parks after its 15-second grace even on a quiet server.

### Key Facts

`OLD` is `bb70ebe` (`v0.8.0`), `NEW` is `e013a79` (`v0.9.0`).

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `v0.9.0`, an annotated tag ("Basalt 0.9.0"), on `e013a79b3a598630784c716f058a0db1185e9f2e`, 2026-12-18 11:54:48 -0500 | `git cat-file -p v0.9.0`, `git log -1 v0.9.0^{}`, 2026-12-18 |
| Distance | 418 commits; `OLD` is an ancestor; 812 files changed | `git rev-list --count`, `git merge-base --is-ancestor`, `git diff --shortstat` |
| Release notes | `docs/changelog/0.9.0.md` § *Upgrading*: no flag removed; changed behaviour listed in § *What changed upstream* | `git show v0.9.0:docs/changelog/0.9.0.md` |
| The server's packages | `pyproject.toml`, `uv.lock` unchanged | `git diff --stat OLD NEW -- pyproject.toml uv.lock` (empty) |
| Flag table | no flag removed; `--kv`, `--spec`, `--draft-log` gain `mistral5`; `--draft-vocab` gains `qwen4exp`, `mistral5`; new `--conversation-idle-seconds`, `--no-prompt-split`, `--pool-spread`, `--reasoning-wrap-up`, `--config`; `--peer-reserve-mib` takes a list | `git diff OLD NEW -- data/flags.toml` |
| The launchers' flags | all six dry runs parse under `NEW`'s `serve.config.parse_settings` | a script over the dry runs on a `v0.9.0` export, 2026-12-18 (tracker, Evidence). The binary's own parse waits for the image (step 5b) |
| `--kv` per model | no change for Flash-Next, Qwen4, Hy4-flash, Inkling, DeepSeek; `mistral5` takes `fp8`, `int8` | `git diff OLD NEW -- 'src/models/*/adapter.cpp'` |
| Launcher refusals | `./run-ink`'s format check (types 40 and 46): `NEW` adds a check that NVFP4 is on all projections or none and still asks `native_expert_supported`; no Q8_0 change | `git diff OLD NEW -- src/models/inkling2/` |
| FFmpeg ABI row | one constant added (`kErrorInval`), the struct offsets unchanged | `git diff OLD NEW -- include/basalt/vision/ffmpeg_abi.hpp` |
| Driver floor | 580; here 620.85.02 | `git show v0.9.0:data/min-driver.txt`; Plan 29 Key Facts |
| Build | `CMakeLists.txt` adds `cmake/cuda_host_flags.cmake` (fortify off for a clang host only; ours is g++); `BASALT_BIN_DIR` defaults to `<source>/bin` | `git show v0.9.0:cmake/cuda_host_flags.cmake`; `git diff OLD NEW -- cmake/platform.cmake` |
| `patches/0001`, re-fitted | `464ef2bdd98a…`, 6 hunks; its `+` lines are the old patch's less `#include <cstdlib>` | `diff` of the two patches' `+`/`-` lines; `PREFLIGHT_ONLY=1 ./build` → `patch fits`, 2026-12-18 |
| `patches/0003`, re-fitted | `466a7bc5bb98…`, 12 hunks; the same `+`/`-` lines as before | the same; `GPU=none scripts/loader-test` → `built: 0 warning lines`, `loader_test: ok`, 2026-12-18 |

---

## Step-by-Step Tasks

### T1: Repin to `e013a79` with both patches re-fitted; owner build; gate on the new image

**File**: `versions.env`, `patches/0001-buffered-io-switch.patch`, `patches/0003-load-in-file-order.patch`, `README.md`

**What to do**:
1. Agent (done at the plan commit, uncommitted): the pin, both patches made by `diff -u` against a `v0.9.0` export,
   `PREFLIGHT_ONLY=1 ./build`, `GPU=none scripts/loader-test`.
2. **Owner**: `./build`.
3. Agent: image id and labels; the log's patch lines; `basalt --version`; gate 1–6 with 2c and 5b; the controls of 5
   and 5b; `README.md` § *Status* and the pin lines; commit.

**Before/After**: `BASALT_SHA=bb70ebecd4fa0a0413aceaa42922f36b3fe810b7` → `BASALT_SHA=e013a79b3a598630784c716f058a0db1185e9f2e`;
`patches/0001` `9749aedd8f99…` → `464ef2bdd98a…`; `patches/0003` `564b3165b3dd…` → `466a7bc5bb98…`.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'vendor/basalt at|patch fits|preflight ok'   # e013a79b…, clean; two patches; preflight ok
GPU=none scripts/loader-test | tail -2                                                # loader_test: ok, == exit:   0
docker image inspect iphands/basalt-blackwell:cu1343-sm120-e013a79 --format '{{index .Config.Labels "ai.basalt.ref"}} {{index .Config.Labels "ai.basalt.patches"}}'
grep -nE 'patching|Hunk|FAILED|uv.lock pins' captures/build_*_e013a79.log
EXTRA_ARGS=--no-such-flag <gate step 5>      # → FAIL(flags) --no-such-flag
EXTRA_ARGS='--ple-io disk' <gate step 5b>    # → FAIL(pack-flags) ./run-hy4: …
# + the full project gate 1–6 with 2c and 5b
```

**Expected observation**: confirmed by the label `e013a79b…` with `0001-buffered-io-switch.patch:464ef2bdd98a` and
`0003-load-in-file-order.patch:466a7bc5bb98`, both patches applied with no offset, `== .venv holds what uv.lock pins` in
the log, `--version` → `v0.9.0`, `flags ok`, six `pack flags ok`, `imports ok`, `server env ok`. Refuted by any `FAIL`, a
build error, or a 5b message other than the accepted one (then the step is read against the new `--gpu-plan` path).
If it cannot be fixed in scope, `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-bb70ebe` stays the rollback.

**Commit**: `[basalt][P31][T1][pins] repin Basalt to v0.9.0 (e013a79), re-fit patches 0001 and 0003`

### T4: Repin to `0a44663` (`main`, v0.9.0 and 45 commits); owner build; gate on its image

*(Added at the revision of 2026-12-18; numbered after T3 so no task is renumbered. Order: T1 → T4 → T2 → T3.)*

**File**: `versions.env`, `README.md`

**Why**: the owner (2026-12-18, after four hours of `./run-m5` on T1's image): "repin to 0a44663b1b26c2965e26979071dd7a7929732d48
(almost the same as 0.9.0 with some extra patches)". It is upstream `main`'s tip that day. Its code commits are mostly
`mistral5`: SDSA attention, indexer scores and top-k, MTP draft key sizing (#3206); quoted call markers kept inside a tool
call's arguments (#3201); prompt reads in decode windows when staging cannot fit, shared staging, expert memory reclaimed
(#3190, #3172); `--gpu-mode peer` takes six cards (#3222). Beside them: `serve` sends Responses-API thinking on one channel
(`8399c28`), `deepseek41` and `qwen4exp` checks, community and docs rows.

**Key facts** (2026-12-18):

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `0a44663b1b26c2965e26979071dd7a7929732d48`, 2026-12-18 17:06:15 -0500, `origin/main`'s tip; no tag | `git fetch origin`, `git log -1`, `git rev-parse origin/main` |
| Distance | 45 commits; `e013a79` is an ancestor; 101 files, 73 outside `docs/` and `community/` | `git rev-list --count`, `git merge-base --is-ancestor`, `git diff --name-only` |
| Flags and packages | `data/flags.toml`, `src/program/cli/arguments.cpp`, `pyproject.toml`, `uv.lock`, `CMakeLists.txt` unchanged; `serve/config.py` adds a note to the slot line and a helper, removes nothing | `git diff --name-only e013a79b..0a44663b`; `git diff … -- serve/config.py` |
| The patches' files | none of the five changed; both patches dry-run with `--fuzz=0`, exit 0, no offset, on an export | `patch -p1 --fuzz=0 --dry-run` on a `git archive` export |
| The patches | unchanged (`464ef2bdd98a`, `466a7bc5bb98`); their headers still say they fit `e013a79b`, true and left so the labels stay the same | `PREFLIGHT_ONLY=1 ./build` → `patch fits` ×2 |

**What to do**:
1. Agent (done at the revision commit, uncommitted): the pin and its comment, `README.md` § *Status* and the pin lines,
   `PREFLIGHT_ONLY=1 ./build`, `GPU=none scripts/loader-test`, gate 1–4.
2. **Owner**: `./build`.
3. Agent: image id and labels, the log's patch lines, `basalt --version`, gate 1–6 with 2c and 5b, the controls of 5 and 5b; commit.

**Before/After**: `BASALT_SHA=e013a79b3a598630784c716f058a0db1185e9f2e` → `BASALT_SHA=0a44663b1b26c2965e26979071dd7a7929732d48`.

**Verify**: T1's commands with `0a44663` for `e013a79` in the image tag and the log name.

**Expected observation**: confirmed by the label `ai.basalt.ref` `0a44663b…` with the same two patch labels as T1, both patches
applied with no offset, `== .venv holds what uv.lock pins`, `flags ok`, seven `pack flags ok`, `imports ok`, `server env ok`.
Refuted by any `FAIL` or a build error. Rollback: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-e013a79`.

**Commit**: `[basalt][P31][T4][pins] repin Basalt to main 0a44663 (v0.9.0 and 45 commits)`

### T5: Repin to `ae6bfba` (`main`, the v0.10.0 tag and two commits); owner build; gate on its image

*(Added at the revision of 2026-12-19. Order: T1 → T4 → T5 → T2 → T3.)*

**File**: `versions.env`, `README.md`

**Why**: the owner (2026-12-19): "SIMPLE: repin to ae6bfba0597210c7c5f9cf245736d908f9594a6f". It is `main`'s tip that day:
`v0.10.0` (`a4cfc94f`, tagged that day) plus the merge of #2580 (`--conversation-cache-park-mode`, how a park reaches the disk
tier) and a community row. A version bump, kept in this plan because the owner asked for it simple and nothing here needs
more than a pin: no flag removed, both patches apply unchanged.

**Key facts** (2026-12-19):

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `ae6bfba0597210c7c5f9cf245736d908f9594a6f`, 2026-12-19 16:24:29 +0000, `origin/main`'s tip; `v0.10.0^{}` = `a4cfc94f` is two commits behind it | `git fetch --tags origin`, `git log`, `git ls-remote --tags origin 'v0.10*'` |
| Distance | 178 commits from `0a44663b`, an ancestor | `git rev-list --count`, `git merge-base --is-ancestor` |
| Release notes | `docs/changelog/0.10.0.md` § *Upgrading*: Muse Glimmer 1.5 (new model); Responses thinking on one channel by `reasoning.summary`; Mistral 5 reads a prompt it cannot stage in decode windows with a warning instead of failing; `--gpu-mode peer` up to six cards on Mistral 5; `/v1/models` names the template's top effort tier (`xhigh` or `high`) where it said `max`, and requests naming `max` run as before | `docs/changelog/0.10.0.md` on an export |
| Flag table | no flag name removed; `--conversation-cache-park-mode` added; `--kv`, `--spec`, `--draft-log` gain `museglimmer` | the sets of `^name.` keys in `data/flags.toml` at both commits, `comm` |
| The server's packages | `pyproject.toml`: `requires-python = ">=3.12, <3.15"` (wheels stop at 3.14); `uv.lock` the same cap, 76 lines of other-Python wheels gone, no package version changed. The image's venv is CPython 3.12.3; the host gate's python 3.14.10 | `git diff -- pyproject.toml uv.lock`; T4's build log (`Using CPython 3.12.3`) |
| Build | `BASALT_BUILTIN_MODELS` gains `museglimmer`; our `-DBASALT_MODELS=all` builds it too (a longer build). No option our Dockerfile passes changed | `git diff -- CMakeLists.txt 'cmake/*'`; `Dockerfile` (`-DBASALT_MODELS`, `-DBUILD_TESTING`, `-DCMAKE_BUILD_TYPE`) |
| The patches' files | `file.hpp`/`file.cpp` gain a file-lock API (`lock_file`, `try_lock_file`, `unlock_file`, `<sys/file.h>`) apart from `0001`'s lines; `loader.cpp`, `loader_test.cpp`, `direct_file.cpp` unchanged | `git diff 0a44663b..ae6bfba0 -- <the five files>` |
| The patches | unchanged (`464ef2bdd98a`, `466a7bc5bb98`): `0001` applies with `--fuzz=0` at offsets 1 and 34 in `file.cpp`, `0003` exactly | `patch -p1 --fuzz=0 --dry-run` on an export; `PREFLIGHT_ONLY=1 ./build` → `patch fits` ×2 |

**What to do**: as T4: agent (done at the revision commit, uncommitted) the pin, `README.md`, preflight, `GPU=none
scripts/loader-test`, gate 1–4; **owner** `./build`; agent labels, log, `--version`, gate 1–6 with 2c and 5b, the controls; commit.

**Before/After**: `BASALT_SHA=0a44663b1b26c2965e26979071dd7a7929732d48` → `BASALT_SHA=ae6bfba0597210c7c5f9cf245736d908f9594a6f`.

**Expected observation**: confirmed by the label `ai.basalt.ref` `ae6bfba0…` with T1's two patch labels, `0001` applied (its
offsets allowed: `--fuzz=0` refuses fuzz, not offsets), `== .venv holds what uv.lock pins`, `--version` `v0.10.0`, `flags ok`,
seven `pack flags ok`, `imports ok`, `server env ok`. Refuted by any `FAIL` or a build error. Rollback:
`IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-0a44663`.

**Commit**: `[basalt][P31][T5][pins] repin Basalt to main ae6bfba (v0.10.0 and 2 commits)`

### T2: Owner boots on the new image; the card cases of `loader_test`

*(Revised: on T4's image, then T5's for what is still open. `./run-m5`'s four hours on T1's image are Plan 32 T3's.)*

**File**: tracker Evidence (read from the owner's running container and their paste)

**What to do**: **Owner**: with the server on `:8700` stopped, `scripts/loader-test`; then boot a launcher and use it.
Agent, read-only: `docker inspect`, `docker logs`, `--version`, the engine log. A launcher the owner does not use is
`skipped` with that reason at close.

**Verify**: the container's image id is T1's and `--version` says `v0.9.0`; its start block and request lines are read.

**Expected observation** *(written before the boot)*:
- **Confirms if**: the start passes its own checks and loads in file order with every share complete (`0003`); with
  `BUFFERED_IO=1` the engine log says `BASALT_BUFFERED_IO=1` (`0001`); `drafter=mtp` and `verify-window=` on the start
  line; requests end `end=stop`; `loader_test: ok` on the card with no `no CUDA device` line.
- **Refutes if**: the start stops on a check; a failed or short load; failed requests; `loader_test: FAIL`.
- **Within noise**: decode rates against v0.8.0's median (569.6 tok/s over 858 replies, Plan 29 T3): the request mix differs per session.

**Commit**: `[basalt][P31][T2][boot] record the owner's boots on v0.9.0`

### T3: Harvest and close

**File**: `context/distilled.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: harvest what the repin taught (the re-fits' causes; `verify-window=`; the 45 % cap gone on Linux if a
boot shows the RAM copy); re-read; move the plan and tracker to `completed/`.

**Verify**: every finding the tracker names is in the file it names; the full gate.

**Expected observation**: N/A — bookkeeping.

**Commit**: `[basalt][P31][close] Basalt repin to v0.9.0: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `patches/0001-buffered-io-switch.patch` | the include hunk re-fitted, header note | P0 |
| `patches/0003-load-in-file-order.patch` | the test's call re-fitted, header note | P0 |
| `README.md` | § *Status*, the pin and patch lines | P1 |

---

## Open Questions / Risks

1. **Risk: T1's files are dirty until the owner's build** (Project Rule P1), and until then every launcher stops with
   `no … image is labelled ai.basalt.ref=e013a79…`. *Mitigation*: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-bb70ebe`
   boots the v0.8.0 image meanwhile and stays the rollback. The running container is not touched.
2. **Risk: long greedy output differs from 0.8.0** (the changelog's prompt-tile change past 32,768 cells). *How we'll settle
   it*: expected, not a fault; noted so a changed long reply is not chased as a regression.
3. **Question: does the RAM copy of `./run`'s and `./run-deepseek`'s experts grow now that the 45 % cap is gone on Linux?**
   *How we'll settle it*: T2, from the start line's `ram` figures if the owner boots either; otherwise deferred to their next boot.

---

## Verification Checklist

- [x] T1: the image's `ai.basalt.ref` label is `e013a79b3a598630784c716f058a0db1185e9f2e` and `ai.basalt.patches` names `0001-buffered-io-switch.patch:464ef2bdd98a` and `0003-load-in-file-order.patch:466a7bc5bb98`; gate 1–6 with 2c and 5b pass on it, with `server env ok`; the controls of 5 and 5b fail
- [x] T4: the image's `ai.basalt.ref` label is `0a44663b1b26c2965e26979071dd7a7929732d48` with T1's two patch labels; gate 1–6 with 2c and 5b pass on it; the controls of 5 and 5b fail
- [x] T5: the image's `ai.basalt.ref` label is `ae6bfba0597210c7c5f9cf245736d908f9594a6f` with T1's two patch labels; gate 1–6 with 2c and 5b pass on it; the controls of 5 and 5b fail
- [x] T2: `scripts/loader-test` on the card — **skipped** on the owner's word (2026-12-19, "close plan 31"), not run; a tracker Follow-up
- [x] T2: a launcher on that image loads its pack with every share complete and serves requests `end=stop` (Mistral 5 on T4's image; Muse, and Muse with Qwen4, on T5's, `--version` `v0.10.0`); the other four `skipped` with the reason (tracker row 2)
- [x] T3: each harvested fact is in the file the tracker names, re-read after writing
- [x] All: findings harvested into `context/` (Rule D)
- [x] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
