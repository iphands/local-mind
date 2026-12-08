# Plan 25 — Local patch: the start reads the pack once, front to back (`BASALT_LOAD_ORDER=file`, `BASALT_LOAD_THREADS`)

> **Status**: in-progress
> **Created**: 2026-12-07
> **Revised**: 2026-12-07 — before the first commit: a T1 for the default packs (the gate failed at HEAD on two
> missing ones), the other tasks one number on
> **Depends on**: Plan 24 T1 (the `bf55f01` pin and its image); Plan 12 T1 (`patches/`, the Dockerfile step, `./build`'s fit check)
> **Goal**: a pack on NFS loads at sequential speed: a local patch reads every file read of the start's pass in file order with a settable reader count, the launchers turn it on, and the owner's boots of the Q6_K_XL pack measure it against the 2026-12-07 failure (00:17–00:32 UTC on 12-08).
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Carry a patch to Basalt's loader that reads the start's pass in file order with N readers, turn it
on in the launchers, and measure the Q6_K_XL boot from NFS that the 900 s start timeout killed at 54%.

**Deliverables**:
1. The launchers' default packs are files that exist again (owner's choice, 2026-12-07): `./run` serves
   the Q6_K_XL pack from NFS, `./run-hy4` and `./preload` the local Hy4-flash copy.
2. `patches/0003-load-in-file-order.patch`: `BASALT_LOAD_ORDER=file` and `BASALT_LOAD_THREADS=N` in
   `src/core/loader.cpp`, with a case in `tests/core/loader_test.cpp`. Unset: upstream's behaviour.
3. `LOAD_ORDER` (default `file`) and `LOAD_THREADS` (default empty = the engine's 8) in `./run`, `./run-hy4`,
   `./run-ink` (and so `./run-qwen4`); gate step 4 and `README.md` follow.
4. The owner's rebuild; `loader_test`'s card cases on the GPU; boots of the Q6_K_XL pack, cold and warm, at
   8, 4 and 2 readers; the `LOAD_THREADS` default chosen from them.
5. Only if T5's best cold pass still nears 900 s: the start timeout becomes an inactivity timeout.
6. Facts harvested into `context/`.

**Estimated effort**: Small–Medium (half a day of agent work; one owner build, four or five boots).

---

## Scope

**In**: `patches/` (new `0003`), `run`, `run-hy4`, `run-ink`, `preload` (T1: its default pack), `lib/common.sh`,
`scripts/loader-test` (T4, the owner's request: the test build as a script), gate step 4 in
`context/plans/RULES.md`, `README.md`, plan bookkeeping, `context/`. T6 only: a serve-side patch and the
launchers' pass-through.
**Out**: `versions.env`, `Dockerfile`, `build` (they already apply and label every `patches/*.patch`);
`vendor/basalt` itself (never edited: the patch is applied inside the image build); the expert-cache size,
`--ple-io`, pinned RAM; sending the patch upstream. If a fix needs to cross this line, **stop** and record
the blocker in the tracker.

---

## Context

The owner's boot of 2026-12-07 (16:17 PST) of `Qwen3.8-FN-UD-Q6_K_XL.basalt` (161 GiB, on noir's NFS) stopped
after exactly 900 s, 54% into the weights. The owner asked what failed, and asked for the reads to be
sequential: noir (10-odd RAID6 drives, 40GbE, 192 GB RAM, ~175 GB of it page cache) reads 800 MB/s and more
in order, and far less at random.

### Pre-Identified Bug/Issue

The owner's paste (2026-12-07), last lines:

```bash
$ ./run models/vllm/jesdga/Qwen3.8-FN-UD-Q6_K_XL.basalt
[server] loading model weights                    [============>           ]  54.7/107.5 GiB  88 MB/s
[server] kv       0.8/15.5GiB cuda0 elastic slots=3
[server] error: the engine did not report READY within 900 s
[server] engine log: /home/ubuntu/.cache/basalt/8f1d260ff5098fe8/engine.log
[server] stopped
```

The engine log of that boot (`storage/cache/basalt/8f1d260ff5098fe8/engine.log`, read 2026-12-07):

```bash
$ grep -n 'BUFFERED_IO=1\|pre-filled\|page-locked cache complement' engine.log | head -3
1:12-08 00:17:00 basalt: BASALT_BUFFERED_IO=1: file reads go through the OS cache (no O_DIRECT)
142:12-08 00:17:16 basalt generate: pre-filled 19134 of 19134 slots from the profile (85087 MB, read in the start's pass; slot 0 verified after it)
147:12-08 00:17:17 basalt: FileExpertSource: allocating 43.95 GiB page-locked cache complement
$ grep 'load: weights' engine.log | sed -n '1p'; awk '$2<"01:00" && /load: weights/' engine.log | tail -1
12-08 00:17:17 basalt load: weights 0 115430533632
12-08 00:32:00 basalt load: weights 62102646272 115430533632
$ awk '$2<"01:00" && /load: weights/{w=$6; if (p!="") c[w-p]++; p=w} END{for (k in c) if (c[k]>100) print "step", k, "x", c[k]}' engine.log
step 13286400 x 242
step 8857600 x 268
step 26572800 x 126
step 22144000 x 128
step 17715200 x 185
step 4428800 x 271
```

Engine start 00:17:00 UTC, killed 00:32:00: 900 s. 62.1 of 115.4 GB in 883 s, ~70 MB/s. Every step of the
counter is a whole number of 4,428,800-byte expert blobs.

The order the loader reads in, observed on a harness (48 blobs of 4,428,800 bytes, every other one of 96,
queued shuffled as the profile queues them; `strace -ff -ttt -e trace=pread64`, per-thread traces merged by
time; tracker Evidence row 3):

```bash
unset (upstream)       reads= 48 backward_steps= 22 worst_back= 398.6 MB  span= 416.3 MB  first10=[68, 22, 44, 50, 70, 40, 46, 56, 86, 60]
order=plan threads=8   reads= 48 backward_steps= 23 worst_back= 398.6 MB  span= 416.3 MB  first10=[68, 22, 44, 50, 70, 40, 46, 56, 86, 60]
```

### Why a file-order switch in the loader

- **Fix the order, not the clock.** The timeout (`serve/engine/process.py:85`, 900 s from start) is what
  fired, but at ~70 MB/s this pass needs ~28 min, and a longer clock gives a boot of half an hour. In file
  order noir's readahead and its RAID stripe reads work, and its 175 GB cache can hold the 161 GiB pack.
  Rejected first: raising or reworking the timeout. It stays T6, conditional on T5's numbers.
- **One queue for the cards' reads and RAM's.** Upstream reads the cards' share first, then RAM's (the
  ~44 GB complement), so a pass split by sorting each part alone still sweeps the file twice, with holes.
  Owner's choice (2026-12-07): one pass, plus a reader-count knob. Rejected: sorting within each sweep.
- **Env switches, as `BASALT_BUFFERED_IO`.** Read in `loader.cpp` only; the server passes its environment
  to the engine (Plan 12 Key Facts). Unset, the loader is upstream's, which keeps T5's A/B honest.
  Rejected: a CLI flag (several option parsers to touch at every repin).

### Key Facts

`[SOURCE]` rows are `vendor/basalt` at `bf55f01`.

| Fact | Value | How confirmed |
|---|---|---|
| Start timeout | `ENGINE_READY_S = 900.0`; deadline set once at process start; progress (stderr, the narrator) never extends it; on expiry `proc.kill()` | `serve/engine/process.py:85`, `:377`, `:409-412` |
| Readers | `Loader(int threads = 8)`, each takes the next ≤16 MiB task (`kChunk`) | `include/basalt/core/loader.hpp:110-112` |
| Read order | the cards' reads first, sorted only by card (`stable_sort`), then RAM's; 3 of the workers take RAM reads queued beside the card reads (`kRamFirst`) | `src/core/loader.cpp:534-543`, `:607-629` |
| The prefill is queued in profile rank order | slots handed out in profile order, each blob a `LoadItem` at its own offset | `src/models/qwen4exp/load/cache_fill.cpp:118-133`, `src/core/expert_source.cpp:381-411` |
| The same pack can be named twice in one plan | by path and by descriptor (`file_fd`), two plan file indexes | `src/core/loader.cpp:185-194` |
| `loader_test` is not built in the image | the Dockerfile configures `-DBUILD_TESTING=OFF` | `Dockerfile` (`cmake -S /opt/basalt …`) |
| cosmo cannot cache the pack; noir can | cosmo 128 GB RAM (`MemTotal: 131827132 kB`) with 50.7 GiB locked and 43.95 GiB pinned at this boot; noir `buff/cache 175267` MiB of 193170 | `/proc/meminfo` 2026-12-07; engine log lines above; the owner's `free -m` on noir, 2026-12-07 |
| NFS mount | `noir40.lan:/main/scratch` nfs4.2, `proto=rdma`, `rsize=1048576` | `mount` 2026-12-07 |

### Rejected Claims

- **"The n-gram table read at 4490 MB/s, so the NFS link is fine and the disks are slow."** That read is
  about 40GbE line rate: it came from noir's (or cosmo's) RAM, not the drives. It says nothing about cold reads.
- **"8 parallel readers are the problem."** The order is. In file order 8 readers form one forward window
  (worst step back 8.9 MB on the harness). Whether fewer readers is faster on noir is T5's measurement.

---

## Step-by-Step Tasks

### T1: the default packs follow the files that exist

**File**: `run`, `run-hy4`, `preload`, `context/plans/RULES.md` (gate step 4), `README.md`

**What to do**: gate step 4 fails at HEAD, before any change of this plan:

```bash
$ DRY_RUN=1 ./run 2>&1 | tail -2; DRY_RUN=1 ./run-hy4 2>&1 | tail -2      # 2026-12-07
## pack not found: /mnt/noir/scratch/ai/llm/models/vllm/jesdga/Qwen3.8-FN-NVFP4-DQ6_K.basalt
##   the default is the NFS copy (is /mnt/noir mounted?); or name another: PACK=<path> ./run
## pack not found: /mnt/noir/scratch/ai/llm/models/vllm/jesdga/Hy4-flash-NVFP4.basalt
##   the default is the NFS copy (is /mnt/noir mounted?); or name another: PACK=<path> ./run-hy4
```

On NFS the DQ6_K pack is now `Qwen3.8-FN-NVFP4-DQ6_K.basalt.bak` and the Hy4-flash pack is gone. A copy of
the Hy4-flash pack is at `models.local/Hy4-flash-NVFP4.basalt`. The owner chose (2026-12-07):
- `./run` defaults to `Qwen3.8-FN-UD-Q6_K_XL.basalt` on NFS.
- `./run-hy4` and `./preload` default to the local Hy4-flash copy.
- `./preload` stops on a pack that is not on NFS ("Nothing to preload"), so in a dry run it now reports
  that and goes on to print the `dd` it would run, as the launchers' dry runs report and do not refuse.
  A real run is unchanged.
- Gate step 4's expected `serve` word and its prose follow; so does `README.md`.

**Verify**:
```bash
DRY_RUN=1 ./run 2>&1 | grep -o 'serve /models/[^ ]*'      # → serve /models/Qwen3.8-FN-UD-Q6_K_XL.basalt
DRY_RUN=1 ./run-hy4 2>&1 | grep -o 'serve /models/[^ ]*'  # → serve /models/Hy4-flash-NVFP4.basalt
DRY_RUN=1 ./preload 2>&1 | tail -1; ./preload; echo $?     # → (DRY_RUN) nothing read; "Nothing to preload.", 0
# + the full project gate 1–6 with 5b: 5b runs ./run's flags through the new pack's own parser
```

**Commit**: `[basalt][P25][T1][run] the default packs follow the files that exist; add Plan 25` — with the plan's
own files: the plan commit alone cannot pass the gate this task fixes.

### T2: the patch

**File**: `patches/0003-load-in-file-order.patch` (new), `README.md` (§ *Build*)

**What to do**: in `src/core/loader.cpp`:
- `file_order()`: `BASALT_LOAD_ORDER` is `file`, `plan`, empty or unset (anything else warns once).
- `load_threads(int)`: `BASALT_LOAD_THREADS` from 1 to 64 replaces the count in `Loader::Loader`; anything else
  warns once and keeps the count.
- Both are read at each use, so the test sets them in-process, and each logs one line on first use.
- In `Loader::run`, in file order, sort the whole `rounds[0]` (cards' reads and RAM's) by
  `(file rank, item off + task off)`. The file rank comes from `fstat` `(st_dev, st_ino)` of each plan file's
  handle, so one pack named twice sorts as one. Then `take()` is a plain `fetch_add`. A plan over 1 GiB logs
  `file order: N reads, X GiB from F file(s), T threads`.
- Bookkeeping that assumed the cards' reads come first now asks the task:
  - `card_left` is one entry per card, counted over the tasks.
  - `card_placed` and `device_left` fire on `it.dev != nullptr`.
  - In upstream's order both are the same as before.
- `tests/core/loader_test.cpp` gains `file_order()`:
  - Host items run against the file's order, through the path and a descriptor of the same file, with an
    item of three pieces and a `Bf16High` conversion. Readers are `1`, `3`, `8`, and the refused `0` and
    `many`. The bytes must be exact.
  - With a card: a RAM read lower in the file than the card's read is placed first, as the bar shows.

**Verify**:
```bash
GIT_NO_LAZY_FETCH=1 git -C vendor/basalt apply --check --verbose patches/0003-load-in-file-order.patch   # → Checking patch ×2, no error
# an export of the pin, the Dockerfile's loop over 0001 then 0003 (patch -p1 --fuzz=0): applies; loader.cpp and loader_test.cpp identical to the tested tree
# host build (scratch, -DBUILD_TESTING=ON -DBASALT_MODELS=qwen4exp) of loader_test on that tree: no warning; CUDA_VISIBLE_DEVICES= ./loader_test → loader_test: ok
# strace harness: order=file threads=1 → backward_steps=0; unset → the upstream order (Pre-Identified Bug/Issue)
# + the project gate 1–6 with 5b (3: "== patch fits: 0003-load-in-file-order.patch")
```

**Commit**: `[basalt][P25][T2][patch] add patches/0003: the start's reads in file order, and a reader count`

### T3: `LOAD_ORDER` and `LOAD_THREADS` in the launchers

**File**: `lib/common.sh`, `run`, `run-hy4`, `run-ink`, `context/plans/RULES.md` (gate step 4), `README.md`

**What to do**:
- One helper in `lib/common.sh` validates the two knobs:
  - `LOAD_ORDER` is `file` or `plan`, and the launchers default it to `file`.
  - `LOAD_THREADS` is empty or 1–64.
- The launchers pass them as `-e BASALT_LOAD_ORDER=<v>` and, when set, `-e BASALT_LOAD_THREADS=<n>`.
- The `== mode:` line says `load=file` (or `load=file×N`, or `load=plan`).
- On an image whose `ai.basalt.patches` label lacks `load-in-file-order`, the launcher prints a
  `== note:` and starts anyway, as for buffered-io.
- `./run-qwen4` inherits from `./run`.
- Gate step 4 asserts:
  - the `-e` words in every launcher;
  - `LOAD_ORDER=plan` and `LOAD_THREADS=4`;
  - refusals of `LOAD_ORDER=x`, `LOAD_THREADS=0` and `LOAD_THREADS=65`.

**Verify**:
```bash
DRY_RUN=1 ./run | grep -c -- '-e BASALT_LOAD_ORDER=file'         # → 1; likewise ./run --single, ./run-hy4, ./run-ink, ./run-qwen4
LOAD_THREADS=4 DRY_RUN=1 ./run-hy4 | grep -o -- '-e BASALT_LOAD_THREADS=4\|load=file×4'   # → both
LOAD_ORDER=x DRY_RUN=1 ./run; echo $?                             # → refused, non-zero
# the serve words of every dry run are unchanged (compare before/after)
# + the full project gate 1–6 with 5b
```

**Commit**: `[basalt][P25][T3][run] LOAD_ORDER=file by default in the launchers, LOAD_THREADS to set the readers`

### T4: owner rebuild; the card cases of `loader_test`

**File**: tracker Evidence

**What to do**:
- **Owner**: `./build`.
- **Owner** (it uses the GPU): build and run `loader_test` from the patched tree with a card visible. The
  agent writes the command into the tracker.
- Agent: record the image id, the `ai.basalt.patches` label and the build log's patch lines, then run the
  gate on the new image.

**Expected observation**:
- **Confirms if**: the label names `0001` and `0003` with their hashes, `patch` reports no fuzz or reject, and
  `loader_test: ok` with the card cases run (no `no CUDA device` line).
- **Refutes if**: the compile fails in `loader.cpp`, or `file order: the ram bytes lower in the file are read
  before the card's` or `cards first: …` fails.

**Commit**: `[basalt][P25][T4][image] record the build with patches/0003 and its card tests`

### T5: owner boots — the Q6_K_XL pack from NFS, cold and warm, 8 / 4 / 2 readers

**File**: tracker Evidence; `run`, `run-hy4`, `run-ink` (the `LOAD_THREADS` default, if T5 picks one)

**What to do**: **Owner**:
1. Boot `./run models/vllm/jesdga/Qwen3.8-FN-UD-Q6_K_XL.basalt` with noir's cache cold (after other large
   reads, or dropped on noir) at `LOAD_THREADS` 8, then 4, then 2. Each later boot is warmer than the one
   before, so note it.
2. Boot once more, warm, at the best setting.
3. Paste the `==` lines and each engine log's `file order:` line.

Agent: from the engine log, the weight pass's seconds and MB/s (first to last `load: weights` line); pick the
default and set it in a follow-up commit.

**Expected observation** *(written before the boot)*:
- **Confirms if**: a cold pass at sustained rates of hundreds of MB/s; the pass done well inside 900 s; `READY`.
- **Refutes if**: a cold pass near the 70 MB/s baseline. Then the order is not the limit, and T6 or a local
  copy is the way.
- **Within noise if**: 8 / 4 / 2 readers differ by less than run-to-run spread. Then keep the engine's 8.

**Commit**: `[basalt][P25][T5][boot] record the Q6_K_XL boots in file order` (+ `[basalt][P25][T5][run] LOAD_THREADS=<n> by default` if one is chosen)

### T6 (conditional): the start timeout becomes an inactivity timeout

**File**: a serve-side patch (`patches/0004-…`), the launchers, gate step 2c (it applies serve-side patches)

**What to do**: only if T5's best cold pass still nears 900 s. `BASALT_ENGINE_READY_S` (default 900); the wait
in `serve/engine/process.py` polls every ≤5 s and extends its deadline while the narrator's `load_status`
changes. Otherwise mark it `skipped`, with T5's numbers as the reason.

**Commit**: `[basalt][P25][T6][patch] the start timeout runs from the last load progress`

### T7: Harvest and close

**File**: `context/distilled.md`, `context/pitfalls.md`, `context/high_level.md`, this plan + tracker, `SERIES.md`

**What to do**:
- `distilled.md`: the start's read order, the 900 s clock, and the measured boots.
- `pitfalls.md`: "a pack on NFS loads at random-read speed" and "the start timeout is not an inactivity timeout".
- `high_level.md`: why we carry `0003`, and **Revisit if** upstream orders its start reads or grows a reader knob.
- Then `git mv` to `completed/`, and mark the plan done in SERIES.

**Commit**: `[basalt][P25][close] load in file order: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `run`, `run-hy4`, `preload` | T1: default packs | P0 |
| `patches/0003-load-in-file-order.patch` | new | P0 |
| `run`, `run-hy4`, `run-ink`, `lib/common.sh` | `LOAD_ORDER`, `LOAD_THREADS` | P0 |
| `context/plans/RULES.md` | gate step 4 | P0 |
| `README.md` | the patch, the knobs | P1 |
| `context/` | harvest | P1 |

---

## Open Questions / Risks

1. **Risk: file order changes what the start does on a card.** In file order the card's share does not
   finish first, and `device_done`'s `into ram` comes later. *Mitigation*: the bytes, counts and shares
   don't depend on order, and nothing reads a slot before `run()` returns. The card case in T4 checks the
   bar, and T5 checks a real boot.
2. **Risk: the patch stops fitting at the next repin.** *Mitigation*: `./build` checks every patch
   (`git apply --check`), and the Dockerfile applies with `--fuzz=0`.
3. **Risk: our tests are not upstream's CI, and the image does not build tests.** *Mitigation*: T2 builds
   `loader_test` on the host from the patched tree, and T4 runs its card cases.
4. **Question: is cold noir fast enough in order?** *How we'll settle it*: T5. If not, T6, or
   `models.local/` (Plan 07's question).
5. **Risk: the knob changes every pack's start, not only NFS ones.** A local NVMe pack loses nothing by
   being read in order. *Mitigation*: `LOAD_ORDER=plan` restores upstream per boot, and T5 shows what it
   costs on this pack.

---

## Verification Checklist

- [x] T1 *(2026-12-07, tracker Evidence row 2)*: the dry runs serve `Qwen3.8-FN-UD-Q6_K_XL.basalt` and the local Hy4-flash pack; gate 1–6 with 5b pass, no `FAIL`
- [x] T2 *(2026-12-07, tracker Evidence rows 3–6)*: `git apply --check` of `0003` on the pin is clean; host `loader_test` prints `loader_test: ok`; the strace harness shows `backward_steps=0` at 1 reader in file order; gate 1–6 with 5b pass
- [x] T3 *(2026-12-07, tracker Evidence rows 7–8)*: every launcher's dry run carries `-e BASALT_LOAD_ORDER=file`; `LOAD_ORDER=x`, `LOAD_THREADS=0` and `65` are refused; the serve words are unchanged; gate passes
- [ ] T4: the new image's label names `0003`; `loader_test: ok` with the card cases run
- [ ] T5: a cold boot of the Q6_K_XL pack reaches `READY`; its weight pass's MB/s is recorded against 70 MB/s
- [ ] T6: done or `skipped` with T5's numbers as the reason
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
