# Plan 29 — Repin Basalt to v0.8.0 (`bb70ebe`): the server's venv from `uv.lock`, the gate's model check without a card, and rebuild the image

> **Status**: in-progress
> **Created**: 2026-12-15
> **Depends on**: Plan 28 T1 (the pin `fc721de` this starts from, `patches/0003`'s form); Plan 12 T1 (`patches/0001`); Plan 25 T4 (`scripts/loader-test`); Plan 27 T1 (`DRAFTER`); Plan 01 (the image recipe, `./build`, the gate)
> **Goal**: `versions.env` pins Basalt `bb70ebe` (the `v0.8.0` tag commit), the image built from it carries both patches and a venv that matches `uv.lock`, the full gate passes on it, and the owner's launchers serve on it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Upstream tagged 0.8.0 on 2026-12-15. Not a pin-only repin: `requirements.txt` is gone (our Dockerfile
installs from it), `patches/0003`'s test half no longer fits, and two gate steps read the new engine wrongly.

**Deliverables**:
1. Gate steps 2c, 5b and 6 that work on v0.7.3 and v0.8.0 alike.
2. `versions.env` at `bb70ebecd4fa0a0413aceaa42922f36b3fe810b7`, the Dockerfile, `patches/0003`, `scripts/loader-test`,
   the launchers' words; the owner's image; gate 1–6 with 5b on it; `README.md`.
3. The owner's boots on the new image.
4. Changed facts harvested into `context/`.

**Estimated effort**: Small–Medium (agent work done in one session but for the steps behind the build; the owner's build and boots).

---

## Scope

**In**: `versions.env`, `Dockerfile`, `patches/0003-load-in-file-order.patch`, `scripts/loader-test`, the comments and
refusal texts of `run`, `run-hy4`, `run-ink` that name a removed flag or value, gate steps 2c, 5b, 6, `README.md`,
plan bookkeeping, `context/` harvest.
**Out**:
- Launcher defaults. `DRAFTER=mtp`, `KV=int8`, `--max-running` and the rest stay (§ *Settings looked at*).
- New flags and features: `--kv-pool full|N`, `--max-loaded-models`, `--max-queue`, `--web-port`, packs in parts.
  `EXTRA_ARGS` reaches the flags.
- The 8-bit Qwen4 pack; a pack with the new draft vocabulary; the open rows of earlier plans.

If a fix needs to cross this line, **stop** and record the blocker in the tracker.

---

## Context

The owner (2026-12-15): "Reping to 0.8.0", with "What MTP should we use? Any settings that should change? What
benefits for Qwen4 ??".

### Pre-Identified Bug/Issue

Today's pin is the 0.7.3 tag commit; upstream has a newer tag:

```bash
grep BASALT_SHA versions.env    # at 8e239a8
git ls-remote --tags https://github.com/jesdga95/basalt.git | tail -2
```

```text
BASALT_SHA=fc721dec25adfb0ea7fb1dcbc2bd05c6508599af
e55eb3f277e801e3e42dd6457a643450e9f1055e	refs/tags/v0.8.0
bb70ebecd4fa0a0413aceaa42922f36b3fe810b7	refs/tags/v0.8.0^{}
```

`patches/0003` (`50d67a10f116…`) on an export of `v0.8.0`, `patch -p1 --fuzz=0 --dry-run`:

```text
checking file src/core/loader.cpp
Hunk #5 succeeded at 667 (offset 4 lines).
...
checking file tests/core/loader_test.cpp
Hunk #1 FAILED at 1051.
Hunk #2 succeeded at 633 (offset -439 lines).
1 out of 2 hunks FAILED
```

### What breaks, and what each gets

| Change upstream | What it breaks here | What this plan does |
|---|---|---|
| `requirements.txt` removed; `pyproject.toml` and `uv.lock`; the build's `python_env` target makes `.venv` with a uv release it downloads at configure (pinned version and SHA-256, `cmake/python_env.cmake`) | the Dockerfile's `COPY … requirements.txt` and `pip install -r` | the build stage makes the venv as upstream's Dockerfile does (`UV_PYTHON=/usr/bin/python3`, system Python only, no Python download); the runtime stage copies `.venv`, `pyproject.toml`, `uv.lock` |
| `basalt serve` runs `basalt doctor`'s checks first and does not start on a problem: driver, card, cuBLAS, **the venv's versions against `uv.lock`**, model file, port | an image without `uv.lock`, or with another version, would build and then refuse every boot | the Dockerfile and gate step 6 both call that check (`serve.doctor.environment_problems`) |
| `loader_test.cpp` split; its card cases are in `loader_test_device.cpp` | `patches/0003` hunk 1 of the test | `file_order` goes at the end of the host file; the code half is the same hunks on moved lines |
| `python_env` is on by default | `scripts/loader-test` would download uv | `-DBASALT_PYTHON_ENV=OFF` there |
| `--gpu-plan` also plans memory on the card and **exits 2 where there is none** (`src/program/cli/gpu.cpp`, `take_cards`) | gate step 5b runs it without a card | step 5b hides the cards and takes that one message as a pass: `parse_options` with the model's `finish_flags` runs before `select_gpus` (`src/program/cli/startup.cpp`) |
| the server reads its flag table from `data/flags.toml` | gate step 2c exports `serve/` and `tools/` only: upstream's fence tests stop on `FileNotFoundError` | it exports `data/` too |
| `--kv q4_0` (Flash-Next, Qwen4), `--no-kv-pool`, `--kv-pool off` removed | no launcher passes them; three texts name them | texts changed |

### Why keep patch, pin and Dockerfile in one task

`./build`'s preflight fails on a patch that does not fit the pin, and the old Dockerfile fails on the new tree, so
none of the three passes without the others. The gate steps go first, in their own commit: they pass on both pins.
Rejected: `uv export` to a requirements file for `pip`. It is a second path to the same versions, and the one
upstream tests is uv. Rejected: `-DBASALT_PYTHON_ENV=OFF` and uv in the runtime stage: the same download, later.

### Settings looked at (the owner's question), and why none moves

- **Drafter: `mtp` stays.** The owner's pack (`09bc931b…`, the current file on the model card) has `mtp/*` and
  `dflash2`, no `dmtp`. The card's separate runs on an RTX 5090 give MTP with the 2026-12-07 weights 529 / 1,052 / 437 tok/s
  (conversation / structured / prose) and DFlash 2 469 / 1,060 / 346. 0.8.0 moves DFlash 2's conversation by 2% (565 to 577,
  `1692f0b80`), not enough to change that. 0.8.0's own page still prints 392 / 529 / 346 for MTP and does not say with which weights.
  On this card, replies of 200 tokens or more, median decode by start: DFlash 2 on v0.7.0 476, 493, 466; MTP on v0.7.1 537, 493, 521,
  on v0.7.3 547, 587, 557 (tracker, Evidence). Engine and requests differ between them: consistent with the card, not an A/B.
- **`--kv int8` stays.** on upstream's RTX 5090 `nvfp4` is about 9% faster on conversation and at 128K of context, level on prose
  and at 500K and 1M, and costs +0.004 to +0.008 KLD; its other gain is room, which a 96 GB card does not lack.
- **`--kv-pool on` stays.** `full` would hold about 27.8 GiB (6 × 400,000) from the start. It costs no speed by upstream's
  measurement, and protects the pool from whatever else takes the card. An option through `EXTRA_ARGS`.
- **`--reasoning-effort xhigh` stays valid**: the server folds it to its `max` tier and Qwen4's encoder gets `xhigh`
  (`serve/frontend.py`, `serve/models/qwen4.py`). `/v1/models` now lists `max, high, low, none`.

### Key Facts

`OLD` is `fc721de`, `NEW` is `bb70ebe` (`v0.8.0`).

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `v0.8.0`, an annotated tag ("Basalt 0.8.0"), on `bb70ebecd4fa0a0413aceaa42922f36b3fe810b7`, 2026-12-15 11:49:28 -0500 | `git cat-file -p v0.8.0`, `git log -1`, 2026-12-15 |
| Distance | 598 commits; `OLD` is an ancestor; 1,319 files changed | `git rev-list --count`, `git merge-base --is-ancestor`, `git diff --shortstat` |
| The launchers' flags | all valid for their model, by `NEW`'s own `parse_settings` and the `models`/`except` fields of `data/flags.toml`; `--kv` values in each model's `kv_formats()` | a script over the five dry runs, 2026-12-15 (tracker, Evidence). The binary's own parse waits for the image (step 5b) |
| Launcher guards | `--kv` for Hy4-flash `fp16`, `fp8`, `f32`; Inkling `fp16`, `fp8`, `int8`, `nvfp4`: the sets they had | `git grep kv_formats v0.8.0 -- src/models/{hy4flash,inkling2}/adapter.cpp` |
| FFmpeg ABI row | unchanged | `diff` of `include/basalt/vision/ffmpeg_abi.hpp` at both pins |
| Driver | 620.85.02 here; 0.8.0 asks for R580 or newer | `nvidia-smi`; `data/min-driver.txt` |
| Devel image | no `python3`, no `uv`, no `curl`; CA certificates present | `docker run` on `CUDA_DEVEL_IMAGE`, 2026-12-15 |
| Docker's default runtime here | `nvidia`, and the image sets `NVIDIA_VISIBLE_DEVICES=all`: a container with no `--gpus` sees both cards; `-e NVIDIA_VISIBLE_DEVICES=void` hides them | `docker info`, `docker run … nvidia-smi -L` both ways, 2026-12-15 |
| `patches/0001` | fits, offsets only (+1, +33, +33): its three files did not change | the dry run; `git diff --stat OLD NEW` |
| `patches/0003`, re-fitted | `564b3165b3dd…`; applies after `0001` with no offset or fuzz; host cases `loader_test: ok` | `PREFLIGHT_ONLY=1 ./build`, `GPU=none scripts/loader-test`, 2026-12-15 |

### Rejected Claims

- **"`--no-kv-pool` in `EXTRA_ARGS` still works for Inkling."** `./run-ink`'s help said so; 0.8.0 refuses it. `--kv-pool full` is
  its replacement.
- **"Step 2c's failure at v0.8.0 is a parser regression."** It is our export without `data/`. Upstream's 15 fence tests
  pass on the whole tree.

---

## Step-by-Step Tasks

### T1: Gate steps 2c, 5b and 6 work on v0.8.0

**File**: `context/plans/RULES.md` (§ *Project gate*)

**What to do**: 2c exports `data/`; 5b runs with `NVIDIA_VISIBLE_DEVICES=void` and passes on the exact text
`gpu 0: CUDA sees 0 of the 1 GPUs chosen`; 6 calls `serve.doctor.environment_problems()` when the image has it.

**Verify**: 2c on `v0.8.0`, `v0.7.3` (`parser ok`) and its control `fb5945a` (`FAIL`); 5b and 6 on the v0.7.3 image, with
5b's controls (`--ple-io disk`, `--slot-full-context`, a bad `--kv`); then the project gate.

**Expected observation**: the v0.7.3 lines are what they were. 5b's new branch and 6's new check cannot run on a real v0.8.0
image before T2; T2 runs them with their controls.

**Commit**: `[basalt][P29][T1][gate] steps 2c, 5b and 6 work on Basalt v0.8.0`

### T2: Repin to `bb70ebe`, owner build, gate on the new image

**File**: `versions.env`, `Dockerfile`, `patches/0003-load-in-file-order.patch`, `scripts/loader-test`, `run`, `run-hy4`, `run-ink`, `README.md`

**What to do**:
1. Agent: the edits of § *What breaks*; `PREFLIGHT_ONLY=1 ./build`; `GPU=none scripts/loader-test`. They stay uncommitted
   until the image exists (gate steps 5, 5b and 6 need one).
2. **Owner**: `./build`.
3. Agent: image id, labels, the log's patch, uv and `.venv` lines; `basalt --version`; `basalt doctor` in the image for its cuBLAS
   line; gate 1–6 with 5b and the controls of 5, 5b; `README.md` § *Status*; commit.

**Before/After**: `BASALT_SHA=fc721dec25adfb0ea7fb1dcbc2bd05c6508599af` →
`BASALT_SHA=bb70ebecd4fa0a0413aceaa42922f36b3fe810b7`; `patches/0003` `50d67a10f116…` → `564b3165b3dd…`.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | grep -E 'patch fits|preflight ok'   # two patches, then preflight ok
GPU=none scripts/loader-test | tail -2                              # loader_test: ok, == exit:   0
docker image inspect iphands/basalt-blackwell:cu1343-sm120-bb70ebe --format '{{index .Config.Labels "ai.basalt.ref"}} {{index .Config.Labels "ai.basalt.patches"}}'
grep -nE 'applying|FAILED|downloading uv|Syncing|uv.lock pins' captures/build_*_bb70ebe.log
EXTRA_ARGS=--no-such-flag <gate step 5>      # → FAIL(flags) --no-such-flag
EXTRA_ARGS='--ple-io disk' <gate step 5b>    # → FAIL(pack-flags) ./run-hy4: …
# + the full project gate 1–6 with 5b
```

**Expected observation**: confirmed by the label `bb70ebec…` with `0001` and `0003:564b3165b3dd`, `== .venv holds what uv.lock
pins` in the log, `--version` → `v0.8.0`, `flags ok`, five `pack flags ok`, `imports ok`, `server env ok`, and a doctor that finds
cuBLAS. Refuted by any `FAIL`, a uv or wheel download that fails, or a venv whose python is not `/usr/bin/python3`. If it cannot
be fixed in scope, put the old files back (`git diff` shows them).

**Commit**: `[basalt][P29][T2][pins] repin Basalt to v0.8.0 (bb70ebe), the venv from uv.lock`

### T3: Owner boots on the new image; the card cases of `loader_test`

**File**: tracker Evidence (read from the owner's running container and his paste)

**What to do**: **Owner**: with the server on `:8700` stopped, `scripts/loader-test`; then boot a launcher and use it. Agent,
read-only: `docker inspect`, `docker logs`, `--version`, the engine log. A launcher the owner does not use is `skipped` with
that reason at close.

**Verify**: the container's image id is T2's and `--version` says `v0.8.0`; its start block and request lines are read.

**Expected observation** *(written before the boot)*:
- **Confirms if**: the start passes its own checks and loads in file order with every share complete; `drafter=mtp`; requests end
  `end=stop`.
- **Refutes if**: the start stops on a check (a package, cuBLAS, the port); a failed load; failed requests.
- **Within noise**: decode rates against v0.7.3's medians (547, 587, 557 tok/s): the request mix differs per session.

**Commit**: `[basalt][P29][T3][boot] record the owner's boots on v0.8.0`

### T4: Harvest and close

**File**: `context/distilled.md`, `context/high_level.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: harvest the venv's new source and the start's checks, `--gpu-plan`'s need for a card, the `nvidia` default runtime
(a container with no `--gpus` sees the cards), the removed values; re-read; move the plan and tracker to `completed/`.

**Verify**: every finding the tracker names is in the file it names; the full gate.

**Expected observation**: N/A — bookkeeping.

**Commit**: `[basalt][P29][close] Basalt repin to v0.8.0: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `Dockerfile` | the venv made by the build, checked against `uv.lock` | P0 |
| `patches/0003-load-in-file-order.patch` | test half re-fitted | P0 |
| `context/plans/RULES.md` | gate steps 2c, 5b, 6 | P0 |
| `scripts/loader-test` | no Python environment | P1 |
| `run`, `run-hy4`, `run-ink`, `README.md` | names of removed values, the pin | P1 |

---

## Open Questions / Risks

1. **Risk: T2's files are dirty until the owner's build** (Project Rule P1), and until then every launcher stops with
   `no … image is labelled ai.basalt.ref=bb70ebe…`. *Mitigation*: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-fc721de`
   boots the v0.7.3 image meanwhile, and stays the rollback. The running container is not touched.
2. **Risk: the venv step has not run.** It downloads uv from GitHub and wheels from PyPI inside the build. *Mitigation*: it is
   upstream's own recipe and base image; the runtime stage's check fails the build on a wrong result.
3. **Risk: step 5b's accepted message changes in a later release.** *Mitigation*: then it is a `FAIL`, which is the safe side.
4. **Question: what stopped the v0.7.3 start of 2026-12-16 04:55 UTC** (`short read at file offset 81522688`, NFS pack)? *How we'll
   settle it*: only if it returns. The host booted 11 minutes after it, and the next start read the same file whole.
5. **Question: do the other three launchers still serve?** They have not booted on v0.7.3 either. *How we'll settle it*: T3, as the
   owner uses them; step 5b checks their flags against their packs.

---

## Verification Checklist

- [ ] T1: step 2c prints `parser ok` on `v0.8.0` and `v0.7.3` and fails on `fb5945a`; steps 5b and 6 pass on the v0.7.3 image and 5b's controls fail
- [x] T2: the image's `ai.basalt.ref` label is `bb70ebecd4fa0a0413aceaa42922f36b3fe810b7` and `ai.basalt.patches` names `0001` and `0003-load-in-file-order.patch:564b3165b3dd`; gate 1–6 with 5b pass on it, with `server env ok`; the controls of 5 and 5b fail
- [ ] T3: `scripts/loader-test` on the card prints `loader_test: ok` with no `no CUDA device` line
- [ ] T3: a launcher on that image (`--version` `v0.8.0`) loads its pack with every share complete and serves requests `end=stop`; the other launchers are recorded or `skipped` with the reason
- [ ] T4: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: findings harvested into `context/` (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
