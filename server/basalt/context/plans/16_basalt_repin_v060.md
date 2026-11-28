# Plan 16 — Repin Basalt to v0.6.0: the pin, the build flag, the patch and the slot flag

> **Status**: in-progress
> **Created**: 2026-11-28
> **Depends on**: Plan 15 T1 (the pin `400b411` this starts from); Plan 12 T1 (`patches/0001`, which no longer fits and is re-fitted here); Plans 01, 11 and 14 (the recipe, `./build`, the three launchers and their gate checks)
> **Goal**: `versions.env` pins Basalt `111b050` (v0.6.0), the image `iphands/basalt-blackwell:cu1343-sm120-111b050` is built from it with the re-fitted buffered-io patch, the launchers pass only flags that engine has, the full gate passes against that image, and each launcher the owner serves from boots its pack on it with requests answered.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Move the Basalt pin from `400b411` (v0.5.7) to the v0.6.0 tag commit. Unlike the last three
repins this one is not the pin alone: v0.6.0 makes `-DBASALT_MODELS` required (our `Dockerfile` does
not pass it), removes `--slot-full-context` (which `./run` passes and all three launchers offer), and
changes `src/platform/direct_file.cpp`, one of the three files `patches/0001` edits.

**Deliverables**:
1. `Dockerfile` passes `-DBASALT_MODELS=all`.
2. `versions.env` at `111b050dac1f1ab2c561b57815cfb6791e0ab31f`; `patches/0001` re-fitted; `run`,
   `run-hy4`, `run-ink` without `--slot-full-context`; the gate's step 4 assertions follow; image
   `cu1343-sm120-111b050` built by the owner, labelled with the new patch hash; gate 1–6 (with 5b)
   pass on it; `README.md` names the new pin, tag and slot behaviour.
3. Owner boots, recorded.
4. Changed facts harvested into `context/`.

**Estimated effort**: Medium (4 h of agent work; the owner's build and boots).

---

## Scope

**In**: `Dockerfile` (one `-D` word), `versions.env`, `patches/0001-buffered-io-switch.patch` (the
`direct_file.cpp` section and the prose header), `run`, `run-hy4`, `run-ink` (the slot flag and its
knob), the gate's step 4 in `RULES.md`, `README.md`, plan bookkeeping, `context/` harvest;
`Dockerfile.dockerignore` and the gate's step 5/5b/6 snippets only if the build or the gate finds a
reason (the pre-read found the five hook names in place).
**Out**: the open rows of Plans 08, 10, 11, 12, 13, 14 and 15; narrowing `BASALT_MODELS` to the
served models; launchers for Gemma 4 or ERNIE-5.5-Flash; `PARALLEL` above 8 in `./run-ink` (the
engine takes 64 there); a `KV_POOL` knob (`EXTRA_ARGS=--no-kv-pool` reaches the flag);
`--ple-io ram` in `./run-hy4`, which the engine takes from this release; `KV=int8` in `./run-ink`;
the MX8 Inkling pack; **an API key default** (see Key Facts, the request monitor); `--api-key-file`;
re-targeting Plan 09's audit; the CUDA base pins; `./publish` runs. If a fix needs to cross this
line, **stop** and record the blocker in the tracker.

---

## Context

The owner asked (2026-11-28): "repin to 0.6.0". A pin change is a plan (`RULES.md` § *When Does a
Change Need a Plan?*), and so are a Dockerfile build flag, a patch and a launcher default; this
release moves all four at once, so they are one plan. Precedent for the pin:
`context/plans/15_basalt_repin_v057.md`; for the patch: `context/plans/12_buffered_io_patch.md`.

### Pre-Identified Bug/Issue

Not a bug in our tree today: three things the new pin breaks, each shown before any edit.

Upstream released past the pin (2026-11-28; the filter keeps `main` and the tags from 0.5.6):

```bash
$ git ls-remote --tags --heads https://github.com/jesdga95/basalt.git 2>&1 | grep -E 'v0\.5\.[67]|v0\.6|refs/heads/main'
76c3722c81d15325bc8e08695b9f1be2c41f79d6	refs/heads/main
1a7446fc863ccbfff298ad21548f7c1731ce6b3c	refs/tags/v0.5.6
1e205ae87cc8e3c04e96db40fd505a75f44685ec	refs/tags/v0.5.6^{}
cea3989c11e7314acc8d0c1c4393c0a7b47dabe6	refs/tags/v0.5.7
400b411c58031d064812ea21a259b2381acdaa3e	refs/tags/v0.5.7^{}
70c4f0f4d1ebcfc07441f86114c0ae57ae88462a	refs/tags/v0.6.0
111b050dac1f1ab2c561b57815cfb6791e0ab31f	refs/tags/v0.6.0^{}
```

**1. The configure stops without `-DBASALT_MODELS`.** `cmake/models.cmake` at the new pin:

```cmake
set(BASALT_MODELS "" CACHE STRING
    "Models to build (required): all, or a semicolon list from: ${BASALT_BUILTIN_MODELS}")
…
if(NOT BASALT_MODELS)
  message(FATAL_ERROR "BASALT_MODELS is not set: pass -DBASALT_MODELS=all to build every model, or a semicolon list "
```

Our `Dockerfile:50-52` passes `-DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=OFF` and nothing else.

**2. `--slot-full-context` is gone.** Changelog 0.6.0 § *Upgrading*: "`--slot-full-context` and the
per-slot split are gone (#808). Slots take their context from a shared KV pool; `--no-kv-pool` gives
every slot its own fixed `--max-context`." `serve/config.py` at the new pin has no such option, and
the server stops at start on an unknown one. `./run` passes it by default (`run:142`); `run-hy4:149`
and `run-ink:159` pass it when `PARALLEL` > 1.

**3. The patch does not fit.** The current `patches/0001` against the v0.6.0 copies of its three
files, in a scratch directory:

```bash
$ patch -p1 --fuzz=0 --no-backup-if-mismatch --dry-run < patches/0001-buffered-io-switch.patch
checking file include/basalt/platform/file.hpp
checking file src/platform/direct_file.cpp
Hunk #1 FAILED at 384.
Hunk #2 FAILED at 416.
2 out of 2 hunks FAILED
checking file src/platform/file.cpp
```

### Why these choices

- **`-DBASALT_MODELS=all`, not a list of the served models.** `all` is what the image has always
  built (the word was the default through v0.5.7) and what upstream's own `Dockerfile` now passes.
  Rejected here: `qwen4exp;hy4flash;inkling2` — a real saving (seven models are built, three are
  served) but a change in what the image holds, which the owner has been offered twice and has not
  chosen. It stays a Follow-ups row and is a one-word edit.
- **`-DBASALT_MODELS=all` lands first, alone (T1).** At `400b411` the word is the default
  (`cmake/models.cmake:10` there: `set(BASALT_MODELS "all" CACHE STRING`), so the recipe with it
  builds the same image at the old pin, and the commit passes the gate before the pin moves.
- **Drop the flag and the knob; do not replace them.** From v0.6.0 "Every slot can reach the whole
  `--max-context`" and "Any other model [than one with a KV pool] gives each slot the whole context's
  cache, so N slots take N times its KV" (`docs/running.md`): for Flash-Next and Hy4-flash what
  `--slot-full-context` asked for is now the only behaviour, so `./run` still means 3 × 362144.
  `SLOT_FULL_CONTEXT=0` asked for the per-slot split, which no longer exists: the launchers refuse
  it by name instead of ignoring it. Rejected: a `KV_POOL` knob for Inkling 2 Mini, the one served
  model with a pool — `./run-ink` runs one slot by default, where "the KV pool is at least one
  session at the whole context", and `EXTRA_ARGS=--no-kv-pool` reaches the flag.
- **Re-fit the patch by setting upstream's new field, not by re-adding our own test.** v0.6.0's
  `DirectFile` gained `no_buffering` and its own buffered fallback for file systems that answer
  `EINVAL` (#835); `bypasses_cache()` already reports the field. The re-fit sets the field from
  `buffered_io()` and opens accordingly: one hunk where there were two, and the read loop's
  short-read rule follows the same field. Rejected: dropping the patch because upstream "falls back
  to buffered reads" — NFS does not answer `EINVAL`, it honours `O_DIRECT`, which is the problem
  Plan 12 solved.
- **One task for pin + patch + launchers + build + gate (T2).** None of them passes the gate alone:
  the re-fitted patch does not fit the old pin (step 3), the old patch does not fit the new one,
  the pin without an image fails steps 5, 5b and 6, and launchers without `--slot-full-context`
  would split `./run`'s context in three on the v0.5.7 image the pin still names.
- **Tag commit over `main`'s tip**, as in every repin: `main` is already past it (`76c3722`).

### Key Facts

Read on 2026-11-28 from the objects of `v0.6.0` in `vendor/basalt`, fetched by the agent with
`git -C vendor/basalt fetch origin` (the checkout stayed at `400b411`, clean). `OLD` is `400b411`,
`NEW` is `111b050`.

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `111b050dac1f1ab2c561b57815cfb6791e0ab31f` = `refs/tags/v0.6.0^{}` (annotated tag `70c4f0f4`), "0.6.0: changelog and index row (Gemma 4 and ERNIE-5.5-Flash, Inkling 2 Mini at 64 requests, the DGX Spark and Arm64, the quality suite, the required -DBASALT_MODELS; …); the version is 0.6.0", committed 2026-11-28 | `git ls-remote`, above; `git log -1 --format='%H %cs %s' NEW` |
| Distance | 289 commits ahead, 0 behind, merge base `400b411` — a strict descendant | `git rev-list --count OLD..NEW`, the reverse, `git merge-base OLD NEW` |
| Headline | two models join (Gemma 4, ERNIE-5.5-Flash): seven under `src/models` (`deepseek41`, `ernie55`, `gemma4`, `hy4flash`, `inkling2`, `qwen35`, `qwen4exp`). "The `.basalt` format stays version 2 and the config stays version 2." | `git show NEW:docs/changelog/0.6.0.md`; `git ls-tree --name-only NEW:src/models` |
| Upgrading, in full | `-DBASALT_MODELS` required; `--slot-full-context` and the per-slot split gone, `--no-kv-pool`, `--checkpoint-pool-mib` (default 4,096); "`--parallel` is refused above what the model batches: Inkling 64, the 27B 32, DeepSeek, Hy4-flash and Flash-Next 8"; "No other flag or config key is removed or renamed." | changelog 0.6.0 § *Upgrading*; gate steps 5 and 5b on the new image decide |
| What our launchers pass | `--slot-full-context`: `run:142` (default, with `--parallel 3`), `run-hy4:149`, `run-ink:159` (only when `PARALLEL` > 1). `PARALLEL` is held to 1..8 in all three (`run:74`, `run-hy4:82`, `run-ink:84`) — within every served model's cap. `--gpu 0` as before | `grep -n 'slot-full-context\|SLOT_FULL_CONTEXT\|PARALLEL' run run-hy4 run-ink` |
| Slots at `NEW` | the server's start line is `slots N × <ctx> ctx` for a model without a pool and `slots N × up to <ctx> ctx` with one (`serve/config.py:351`); a model with a KV pool is Inkling 2 Mini (`docs/configuration/index.md:155`) | `git show NEW:serve/config.py`, `NEW:docs/running.md`, `NEW:docs/configuration/index.md` |
| Recipe inputs | `.dockerignore`, `requirements.txt`, `LICENSE`: the same blob at both pins. Upstream's `Dockerfile` changed in one word, `-DBASALT_MODELS=all`. `THIRD_PARTY_LICENSES` changed (copied whole). `tools/model_file.py` changed in its writer only: the header (`"<8sIIQ40s"`) and entry layout our `lib/common.sh` readers follow are untouched | `git rev-parse OLD:<f>` against `NEW:<f>`; `git diff OLD NEW -- Dockerfile tools/model_file.py` |
| Build inputs that moved | `CMakeLists.txt`: `project` 0.6.0, `include(cmake/target_arch.cmake)` (new, with `cmake/arm64.cmake`), the two models' targets; no new `find_package` (`CUDAToolkit`, `Threads`, `Python3`), `cmake_minimum_required` still 3.24, C++20. Ten new `data/` files: `data/profiles/gemma4-30x128.prof`, `ernie55-43x512.prof`, eight `data/bench/*.ids` — our runtime stage copies `data/` whole | `git show NEW:CMakeLists.txt \| grep -n`; `git diff --no-renames --name-status OLD NEW -- cmake data` |
| The patch's three files | `include/basalt/platform/file.hpp`, `src/platform/file.cpp`: the same blob at both pins. `src/platform/direct_file.cpp` changed (#835): `Impl` gained `bool no_buffering`; `open` sets it, opens with `O_DIRECT`, and on `EINVAL` opens again without it; the worker's `pread` became a loop that reads to the asked length and treats "unaligned short O_DIRECT read" as end of file only when `no_buffering`; `bypasses_cache()` is `is_open() && impl_->no_buffering` | `git rev-parse` pairs; `git diff OLD NEW -- src/platform/direct_file.cpp` |
| The re-fit, rehearsed | the two unchanged sections apply as they are; in `direct_file.cpp` one hunk at `:400` replaces `impl_->no_buffering = true;` and the `::open` line with `impl_->no_buffering = !buffered_io();` and `O_RDONLY \| (impl_->no_buffering ? O_DIRECT : 0) \| O_CLOEXEC`. 3 files, 6 hunks (was 7): the old second hunk, on `bypasses_cache()`, is upstream's own line now | scratch directory with the three files from `NEW`, `patch -p1 --fuzz=0`; `git apply --check` on the checked-out tree and a compile check are T2 step 2 |
| The patch's fallbacks | readers that answer `open_unbuffered`'s `-1`: `src/core/loader.cpp`, `model_file.cpp`, `file_reads.cpp` are the same blob at both pins; `src/vision/mmproj.cpp`, `src/core/conversation_store.cpp`, `src/core/expert_source.cpp`, `src/ngram/ple_reader.cpp` changed, none in a line that names `open_unbuffered`, `DirectFile`, `O_DIRECT`, `bypasses_cache` or `pread` | `git rev-parse` pairs; `git diff OLD NEW -- <f> \| grep -nE '^[+-].*(open_unbuffered\|DirectFile\|O_DIRECT\|bypasses_cache\|buffered\|pread)'` prints nothing for each. A sweep of every caller in the checked-out tree, the two new models included, is T2 step 2 |
| The patch's route into the engine | the server still hands the engine its whole environment (`env = dict(os.environ)`, `serve/engine/vision.py:631` at `NEW`) | `git show NEW:serve/engine/vision.py \| grep -n os.environ` |
| Gate hooks | `serve/config.py` at `NEW` defines `engine_flags_of` :30, `server_options` :40, `parse_settings` :268, `build_parser` :544; `serve/engine/vision.py` defines `model_plan` :48 with the signature it had at `OLD` | `git show NEW:<file> \| grep -n '^def '` |
| **The request monitor** | new and "Always on": the server keeps each model's last 100 requests in memory — "the recent calls' input, output, reasoning and raw response", up to 131,072 characters a field — and serves them at `/api/monitor` (page `/api-monitor`). The data route's only guard is `_authorized()`, which answers true when no API key is set. Our launchers set no key unless `API_KEY` is given, and bind `0.0.0.0:8700` | `git show NEW:serve/monitor.py` (`RECORDS = 100`, `CHARS = 131072`); `NEW:serve/handler.py:380-388`, `:432-440`. **So on this image anyone who can reach `cosmo.lan:8700` can read the last 100 prompts and replies, where before they could only use the model** — Open Questions 3 |
| Other server changes | `--model-cache-mib`, `--kv-pool`/`--no-kv-pool`; routes `/models/load`, `/models/unload`; "engine log lines carry their time"; a hardening pass of "about 30 pull requests" (HTTP input validation, locking, parser bounds) | changelog 0.6.0 § *Server*; `git diff OLD NEW -- serve/config.py` |
| Flash-Next | no flag-parser change (`src/models/qwen4exp/flags.cpp`, the same blob); a resident `--kv fp16` now runs with slots beside `int8` (`kv_batch_test.cpp`); 78 files of its folder changed | `git rev-parse` pair; `git diff OLD NEW -- tests/models/qwen4exp/cli/kv_batch_test.cpp` |
| Hy4-flash | takes `--ple-io direct\|ram` now (#841) — the flag whose absence sent Plan 11 to `./preload`; "prompts up to 24% faster", "4.7 to 6.2% faster decode" | `git diff OLD NEW -- src/models/hy4flash/adapter.cpp`; changelog — the speeds are upstream's claims |
| Inkling 2 Mini | `--parallel` up to 64 on a shared KV pool; "One-slot decode is level with 0.5.7"; "Packs with `dspark.*` run as before" | changelog 0.6.0 § *Inkling 2 Mini* — upstream's claims. Ours to compare with: Plan 15 tracker, Evidence row 10 |
| Size of the change | 795 files: `src/models` 213 (`qwen4exp` 78, `inkling2` 46, `deepseek41` 26, `ernie55` 26, `gemma4` 22, `hy4flash` 14, `qwen35` 1), `include` 103, `docs` 91, `serve` 87 (44 of them tests), `tools` 74, `tests` 69, `src/kernels` 44, `src/program` 37, `src/core` 15, `src/prefill` 15, `data` 10 | `git diff --no-renames --name-only OLD NEW`, counted by directory |
| The tag | annotated, tagger Jesus Gulfo, no signature block | `git -C vendor/basalt cat-file -p v0.6.0` |
| Build cost | v0.5.7's five models took 358.1 s at `JOBS=16`, 461 ninja targets, image 3.5 GB; seven models now | Plan 15 tracker, Evidence row 7; the new figure is recorded in T2 |
| Gate baseline, old pin | passes 1–6 with 5b on `iphands/basalt-blackwell:cu1343-sm120` (`6ffa8feb7a69`) — tracker Evidence row 1 | run 2026-11-28 before the plan commit |
| Rollback image | `cu1343-sm120-400b411` (`6ffa8feb7a69`) stays on disk; `./build` tags only `…-111b050`. **A launcher from this plan on that image needs the flag back**: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 EXTRA_ARGS=--slot-full-context ./run`; `./run-ink` and `./run-hy4` at one slot need nothing | `docker images iphands/basalt-blackwell`, 2026-11-28; `build`; `serve/config.py` at `OLD` (without the flag `--max-context` is divided among the slots) |
| A server is up | container `basalt`, three days, serving Inkling 2 Mini on `6ffa8feb7a69`; a build does not touch it | `docker ps`, `docker inspect`, 2026-11-28 |

### Rejected Claims

- **"Upstream now falls back to buffered reads, so the patch can go."** Only on `EINVAL`. NFS honours
  `O_DIRECT`; the reads then miss cosmo's page cache, which is what stalled Plan 11's boot.
- **"Dropping `--slot-full-context` changes what `./run` serves."** Not at v0.6.0: Flash-Next has no
  KV pool, so each of its slots holds the whole context's cache, as the flag asked. T3's `./run` boot
  is the check (`slots 3 × 362144 ctx`). It *does* change on an older image — the rollback line.
- **"Keep `SLOT_FULL_CONTEXT` as a no-op for compatibility."** A knob that is read and ignored says
  `0` did something. `1` is accepted silently because it is what happens; `0` is refused by name.
- **"The request monitor is our launchers' bug."** It is upstream behaviour on a port our launchers
  have always opened without a key (`audit/posture.md`'s action list already names that). This plan
  does not change the default; it reports the new exposure and leaves the decision with the owner.
- **"`vendor/basalt` can be probed with plain git."** `GIT_NO_LAZY_FETCH=1` on every probe that is
  not a deliberate read of a named file.

---

## Step-by-Step Tasks

### T1: `Dockerfile` passes `-DBASALT_MODELS=all`

**File**: `Dockerfile`, `README.md` (§ *Build*, if it names the model set)

**What to do**: add the word to the configure line; say in the comment above it why.

**Before** (`Dockerfile:50-52`):
```dockerfile
RUN cmake -S /opt/basalt -B /opt/basalt/build -G Ninja \
        -DCMAKE_BUILD_TYPE=Release \
        -DBUILD_TESTING=OFF \
```

**After**:
```dockerfile
RUN cmake -S /opt/basalt -B /opt/basalt/build -G Ninja \
        -DCMAKE_BUILD_TYPE=Release \
        -DBUILD_TESTING=OFF \
        -DBASALT_MODELS=all \
```

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'no warnings found|preflight ok'   # → both; the lint reads the Dockerfile
# + the full project gate 1–6 with 5b, still on the v0.5.7 pin and image
```

**Expected observation**:
- **Confirms if**: the Dockerfile lint and the gate pass at the old pin. That the configure accepts
  the word is shown only by a build: T2's, at the new pin.
- **Refutes if**: the lint rejects the line.
- **Within noise if**: n/a — a static edit.

**Commit**: `[basalt][P16][T1][dockerfile] pass -DBASALT_MODELS=all, required from Basalt 0.6.0`

### T2: The v0.6.0 change set — pin, patch, launchers, owner build, gate on the new image

**File**: `versions.env`, `patches/0001-buffered-io-switch.patch`, `run`, `run-hy4`, `run-ink`, `context/plans/RULES.md` (gate step 4), `README.md`

**What to do**, in this order — nothing is committed until step 6:
1. Agent: edit `versions.env` (below). `PREFLIGHT_ONLY=1 ./build` now checks `vendor/basalt` out at
   the new SHA and stops at `patch does not fit` — wanted, and recorded.
2. Agent: re-fit `patches/0001` against the checked-out tree: the two unchanged sections as they
   are, the `direct_file.cpp` section as in Key Facts, the prose header naming `111b050d (v0.6.0)`
   and what changed. `git -C vendor/basalt apply --check`; both `.cpp` files through
   `g++ -std=c++20 -fsyntax-only` against the new headers with the patch applied in a scratch copy
   (never in `vendor/basalt`). Then `grep -rn 'open_unbuffered\|DirectFile' src include` against the
   same grep at `400b411`: every new or moved caller is read, and one with no cached path when
   `open_unbuffered` answers -1 is a stop.
3. Agent: the launchers. In `run`, `run-hy4`, `run-ink`: no `--slot-full-context`; no
   `SLOT_FULL_CONTEXT` default or knob row; `SLOT_FULL_CONTEXT=0` in the environment is refused
   with the reason, `1` is accepted and does nothing; the `== slots` line says what the engine will
   do (`N slots × MAX_CONTEXT` for Flash-Next and Hy4-flash, `N slots × up to MAX_CONTEXT, one KV
   pool` for Inkling 2 Mini above one slot). `shellcheck -x` each.
4. Agent: gate step 4 in `RULES.md`: `./run`'s default must **not** carry `--slot-full-context`
   (was: must), `SLOT_FULL_CONTEXT=0 ./run` must refuse, `SLOT_FULL_CONTEXT=1 ./run` must not. Then
   `PREFLIGHT_ONLY=1 ./build` (wanted: `== patch fits`, `preflight ok`) and gate steps 1–4 on the
   dirty tree (step 4 prints `image: stub:none` until the image exists). Hand off with the `dirty:`
   line naming every file.
5. **Owner**: `./build` → `iphands/basalt-blackwell:cu1343-sm120-111b050`. Log:
   `captures/build_<date>_111b050.log`.
6. Agent: the image id and labels (`ai.basalt.ref`, and `ai.basalt.patches` with the **new** hash);
   the build log's configure line naming the models, `== applying 0001-buffered-io-switch.patch`
   with no fuzz, the compile step's time and target count; `BASALT_BUFFERED_IO` in the binary; gate
   1–6 with 5b on the new image; step 5's negative control, and step 5 with
   `EXTRA_ARGS=--slot-full-context` (wanted: `FAIL(flags) --slot-full-context`, the proof the flag
   is gone from that image). `README.md`. Tracker row, commit.

**Before** (`versions.env`):
```bash
# Basalt: v0.5.7, the tag's commit (owner decision 2026-11-25, Plan 15). Was ff0b978d (v0.5.5,
# Plan 13); before that ad274aa8 (v0.5.0, Plan 10), d3b75742 (v0.4.1, Plan 08) and dc047a77 (main
# on 2026-11-04, the v0.2.1 engine).
BASALT_REPO=https://github.com/jesdga95/basalt.git
BASALT_SHA=400b411c58031d064812ea21a259b2381acdaa3e
```

**After**:
```bash
# Basalt: v0.6.0, the tag's commit (owner decision 2026-11-28, Plan 16). Was 400b411c (v0.5.7,
# Plan 15); before that ff0b978d (v0.5.5, Plan 13), ad274aa8 (v0.5.0, Plan 10), d3b75742 (v0.4.1,
# Plan 08) and dc047a77 (main on 2026-11-04, the v0.2.1 engine).
BASALT_REPO=https://github.com/jesdga95/basalt.git
BASALT_SHA=111b050dac1f1ab2c561b57815cfb6791e0ab31f
```

**Before** (`patches/0001`, the `direct_file.cpp` section — two hunks against v0.5.0's text):
```diff
-    impl_->fd = ::open(path.c_str(), O_RDONLY | O_DIRECT | O_CLOEXEC);
+    impl_->fd = ::open(path.c_str(), O_RDONLY | (buffered_io() ? 0 : O_DIRECT) | O_CLOEXEC);
…
-bool DirectFile::bypasses_cache() const { return is_open(); }
+bool DirectFile::bypasses_cache() const { return is_open() && !buffered_io(); }
```

**After** (one hunk against v0.6.0's text):
```diff
-    impl_->no_buffering = true;
-    impl_->fd = ::open(path.c_str(), O_RDONLY | O_DIRECT | O_CLOEXEC);
+    impl_->no_buffering = !buffered_io();   // local patch (patches/0001): BASALT_BUFFERED_IO=1 opens without the flag
+    impl_->fd = ::open(path.c_str(), O_RDONLY | (impl_->no_buffering ? O_DIRECT : 0) | O_CLOEXEC);
```

**Before** (`run:140-146`, and the same shape in `run-hy4` and `run-ink`):
```bash
  if [[ $SLOT_FULL_CONTEXT == 1 ]]; then
    serve_args+=(--slot-full-context)
    slots="$PARALLEL slots × $MAX_CONTEXT (slot-full-context)"
```

**After**: no branch; `slots="$PARALLEL slots × $MAX_CONTEXT"` (and the pool wording in `run-ink`),
with the refusal of `SLOT_FULL_CONTEXT=0` beside the other knob checks.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'patch fits|preflight ok'                # → both lines
for l in run run-hy4 run-ink; do DRY_RUN=1 ./$l 2>&1 | grep -c -- --slot-full-context; done   # → 0 0 0
SLOT_FULL_CONTEXT=0 DRY_RUN=1 ./run; echo $?                                     # → a refusal that names the knob; non-zero
img=$(bash -c 'source lib/common.sh; load_pins; image_for_pin'); echo "$img"     # → an iphands/basalt-blackwell tag
docker image inspect -f '{{index .Config.Labels "ai.basalt.ref"}}' "$img"         # → 111b050dac1f1ab2c561b57815cfb6791e0ab31f
docker image inspect -f '{{index .Config.Labels "ai.basalt.patches"}}' "$img"     # → 0001-buffered-io-switch.patch:<the re-fitted file's hash>
EXTRA_ARGS=--no-such-flag <gate step 5>                                         # → FAIL(flags) --no-such-flag
EXTRA_ARGS=--slot-full-context <gate step 5b>                                   # → FAIL(pack-flags) …: unknown argument: --slot-full-context
#   (corrected at T2: step 5 passes this flag — two stale messages in the binary still spell it; 5b runs the parser)
# + the full project gate 1–6 with 5b
```

**Expected observation**:
- **Confirms if**: the build's configure names the models and does not stop; the patch applies with
  no fuzz and the binary holds `BASALT_BUFFERED_IO`; step 5 prints `flags ok (…)`, step 5b four
  `pack flags ok` lines (`./run`'s still ending `--batch 3`) and step 6 `imports ok (N serve
  modules)`, all from the image labelled with the new SHA; both step 5 controls fire.
- **Refutes if**: the configure stops on `BASALT_MODELS`; the patch does not apply or does not
  compile; a new caller of `open_unbuffered` or `DirectFile` has no cached path; step 5 or 5b names
  a flag a launcher still passes; step 6 names a module that needs a file our runtime stage does not
  copy (`serve/monitor.py`, `serve/parking.py`, `serve/api/logs.py`, `serve/util/ui_state.py` and
  two model dialects are new).
- **Within noise if**: the flag and module counts differ from the v0.5.7 image's (164 engine flags
  known, 46 serve modules), or the build is slower and the image larger with seven models — only
  `FAIL` lines matter. Record the figures.

If the build or gate fails in a way this plan's scope cannot fix: put `versions.env`, the patch and
the three launchers back **by hand from `git show HEAD:<file>`** (nothing was committed; no
`git restore`, no `git checkout --`), re-run `PREFLIGHT_ONLY=1 ./build` so `vendor/basalt` returns
to `400b411`, and record the blocker. The old image stays on disk.

**Commit**: `[basalt][P16][T2][pins] repin Basalt to 111b050 (v0.6.0): re-fit the patch, drop --slot-full-context`

### T3: Owner boots — `./run-ink`, `./run`, `./run-hy4` — with requests answered

**File**: tracker Evidence (read by the agent from the running container, as Plans 13–15 did)

**What to do**: **Owner**: `docker stop basalt`, then the launcher wanted, and requests from the
owner's own client as `cosmo-6000`. When the owner says a launcher is up — or the agent next finds
one up on the new image — the agent reads `docker inspect basalt`, `docker logs basalt` and the
engine log and records the image id, the words, the start block and the request lines. The agent
sends no request of its own to a one-slot server.

**Verify**: the logs are read, not inferred (`RULES.md` § *Project gate* → Look at it).

**Expected observation**:
- **Confirms if**: the container's image id is the one labelled `111b050…`; the engine log's first
  line is the patch's (`BASALT_BUFFERED_IO=1: file reads go through the OS cache`); the engine
  accepts each launcher's flags; requests finish with `end=stop`. For `./run`: `slots 3 × 362144
  ctx` — three whole contexts with no flag asking for them. For `./run-ink`: one slot at 362144,
  every expert on the card.
- **Refutes if**: the engine refuses a flag; `./run` reports fewer than three slots or less than
  362144 a slot; a prompt stalls on disk reads (then the re-fit does not do what the old patch did);
  the patch's line is missing from the engine log.
- **Within noise if**: load time, rates and the VRAM/RAM split differ from v0.5.7's (Plan 15
  tracker, Evidence row 10) or v0.5.5's. Record them; the owner's traffic is not a bench.

A launcher the owner has not served from when the plan closes is recorded `skipped` in its row,
with that reason, by the owner's decision. **`./run` matters most here**: it is the launcher whose
words changed.

**Commit**: `[basalt][P16][T3][boot] record the owner boots on v0.6.0`

### T4: Harvest and close

**File**: `context/distilled.md`, `context/high_level.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: dated superseding notes in `distilled.md` (the image, build time and size, flag and
module counts, the slot rule, the request monitor and who can read it, the patch's new shape and
hash, boot numbers), each tagged with how it is known; `high_level.md`: why `all`, why the knob was
dropped, why the patch sets upstream's field; `pitfalls.md`: a repin can be more than the pin —
read § *Upgrading* for build flags and removed options before promising a one-line change, and
check the patch's files first. Carry the Follow-ups. Then `git mv` to `completed/`, SERIES done.

**Verify**: every finding the tracker mentions is found by `grep` in the file it names; the full gate.

**Commit**: `[basalt][P16][close] Basalt repin to v0.6.0: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `Dockerfile` | `-DBASALT_MODELS=all` | P0 |
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `patches/0001-buffered-io-switch.patch` | the `direct_file.cpp` section, the header; a new hash | P0 |
| `run`, `run-hy4`, `run-ink` | no `--slot-full-context`, no `SLOT_FULL_CONTEXT` knob, the refusal | P0 |
| `context/plans/RULES.md` | gate step 4's assertions on the slot flag | P0 |
| `README.md` | Status, Pins, tag names, the knob tables, the rollback line, the request monitor | P1 |
| `context/plans/SERIES.md` | bookkeeping | P1 |
| `context/distilled.md`, `context/high_level.md`, `context/pitfalls.md` | harvest | P1 |

---

## Open Questions / Risks

1. **Risk: seven files are dirty across the owner's build (T2 steps 1–5), in a worktree with two
   writers (Project Rule P1)** — `versions.env`, the patch, three launchers, `RULES.md`, and
   `README.md` at step 6. *Mitigation*: the handoff's `dirty:` line names each; no `context/` or
   plan file other than `RULES.md` is left uncommitted; `RULES.md`'s edit is the gate text that must
   match the launchers, so it cannot land before them.
2. ~~**Risk: between the pin edit and the build, every launcher refuses.**~~ RESOLVED (T2): the image
   exists; the build started within minutes of the edits (tracker Evidence row 9).
3. **Question (the owner's): should the launchers require or default an API key now that the server
   shows recent prompts and replies to anyone who can reach the port?** *Why it matters*: until
   v0.6.0 an open `:8700` lent out the model; from v0.6.0 it also lends out the last 100
   conversations. *How we'll settle it*: reported to the owner with this plan; `API_KEY=… ./run-ink`
   closes it today with no code change. A default is a launcher change, out of scope here.
4. **Risk: a re-fitted patch that applies and compiles but reads differently.** The worker's read
   loop is new: under buffered reads it now continues until the asked length where the old code
   returned what one `pread` gave. *Mitigation*: that is upstream's own buffered path (the `EINVAL`
   fallback uses it); T3 watches a Flash-Next boot, the model that reads its table through
   `DirectFile` hardest (`--ple-io ram` locks it in RAM at start), and the first-line check.
5. **Risk: a model behaves differently.** 78 files of Flash-Next's folder changed, 46 of Inkling's,
   and checkpoints moved to a shared pool (`--checkpoint-pool-mib`, 4,096 MiB of page-locked RAM
   held from start). *Mitigation*: T3's boots; the v0.5.7 image stays as the rollback.
5a. **FOUND at T3 (2026-11-28): the Inkling pack in use does not run on v0.6.0.** It loads, then every
   request fails in the new decode kernels, which take NVFP4 or MXFP8 experts and not the Q8_0 of
   the 0.5.5 pack's layers 20–23 (tracker Evidence row 12). Not fixable inside this plan's scope
   (the MX8 pack is Out): the rollback image serves the old pack, and Plan 18 covers the new one.
6. **Risk: the image is published before it has booted.** As in Plans 13 and 15. *Mitigation*: the
   immutable tag names the commit; the moving tags are the owner's to move.
7. **Risk: seven plans are open underneath this one** (08, 10, 11, 12, 13, 14, 15). *Mitigation*:
   their files are not edited here; the tracker's Follow-ups name each decision.
8. **Risk: the built pin is unaudited** — and this release adds an always-on store of request text.
   *Mitigation*: Follow-ups row; nothing in `context/audit/` covers any pin since `dc047a7`.

---

## Verification Checklist

- [x] T1: the Dockerfile lint and the full gate pass at the old pin with `-DBASALT_MODELS=all` in the configure line *(2026-11-28, tracker Evidence row 5)*
- [x] T2: `image_for_pin` prints a tag whose `ai.basalt.ref` label is `111b050dac1f1ab2c561b57815cfb6791e0ab31f` and whose `ai.basalt.patches` label carries the re-fitted patch's hash; no launcher's dry run prints `--slot-full-context`; `SLOT_FULL_CONTEXT=0` is refused; gate steps 5, 5b and 6 pass on the image; step 5's unknown-flag control fires; the removed flag is refused by step 5b, not by step 5 *(2026-11-28, tracker Evidence rows 8–11; step 5 passes `--slot-full-context` because two stale messages in the binary still spell it)*
- [ ] T3: each boot's container names the `111b050` image and the pack; the patch's line is in the engine log; finished requests from each launcher are recorded, or its row says `skipped` and why
- [ ] T4: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
