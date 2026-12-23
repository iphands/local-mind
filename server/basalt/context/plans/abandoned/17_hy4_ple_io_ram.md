# Plan 17 — Hy4-flash holds its Engram table in RAM: `--ple-io ram` in `./run-hy4`

> **Status**: abandoned
> **Revised**: 2026-12-23 — **abandoned 2026-12-23 (owner decision, Plan 38): the owner removed the Hy4-flash pack, and `./run-hy4-flash` went with it.** Closed at 1/3 tasks; whether `--ple-io ram` answers a long Hy4-flash prompt from NFS was never shown.
> **Created**: 2026-11-28
> **Depends on**: Plan 16 T2 (the v0.6.0 image: the first engine that takes `--ple-io` for Hy4-flash); Plan 11 (`./run-hy4`, gate step 5b)
> **Goal**: `./run-hy4` passes `--ple-io ram` by default, so the engine reads the Engram table once at start and locks it in RAM, and a prompt of 14,150 tokens or more is answered from the NFS pack with no `./preload` run first.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Give `./run-hy4` the knob `./run` has had from the start: `PLE_IO`, default `ram`.

**Deliverables**:
1. `run-hy4`: `PLE_IO` (`ram` | `direct`); the gate's step 4 and 5b follow; `README.md`.
2. One owner boot from NFS without `./preload`, with a long prompt answered, recorded.
3. Harvest: whether `./preload` is still needed, said in `README.md` and `context/`.

**Estimated effort**: Small (1 h of agent work; one owner boot).

---

## Scope

**In**: `run-hy4` (the knob, the flag, the header prose, the NFS note), the gate's step 4 assertions
and step 5b's negative-control prose in `RULES.md`, `README.md`, plan bookkeeping, `context/` harvest.
**Out**: `./preload` itself (it stays; whether it is still worth running is T2's finding);
`./run` and `./run-ink`; the buffered-io patch; the open rows of Plans 11 and 12, which wait on the
same boot — their trackers get a pointer at T2, not an edit of their tasks; `PARALLEL` for Hy4-flash.

---

## Context

The owner asked (2026-11-28): "Yes add --ple-io ram to ./run-hy4", after Plan 16's pre-read reported
that v0.6.0 gives Hy4-flash the flag. A launcher default is a plan (`RULES.md` § *When Does a Change
Need a Plan?*).

### Pre-Identified Bug/Issue

Hy4-flash looks up 64 rows of a 59 GiB Engram table for every prompt token. Through v0.5.7 the engine
could only read them from the pack row by row, and from NFS that stalled (Plan 11 tracker; `README.md`
§ *Prerequisites*: "prompts read at 53 tok/s … a 14,150-token prompt" stopped by the engine's 60 s
watchdog). `run-hy4:7-8` still says so:

```bash
# Hy4-flash is not Flash-Next, and ./run's flags do not fit it: it has no --ple-io (its 63 GB Engram
# n-gram table is always read from the pack, 64 rows per prompt token, never held in RAM), its KV
```

and the engine at the old pins refused the flag — gate step 5b's recorded negative control
(`RULES.md:572`): `EXTRA_ARGS='--ple-io ram'` → `FAIL(pack-flags) ./run-hy4: unknown argument: --ple-io`.

At v0.6.0 (`vendor/basalt` at `111b050`):

```bash
$ grep -n 'ple_io\|ple-io' vendor/basalt/src/models/hy4flash/adapter.cpp
60:    // --kv (the sparse layers' latent rows, fp16 by default or fp8), --ple-io (Engram table reads) and, DFLY HOOK, --spec and its companions as DeepSeek's
71:        if (a == "--ple-io") {
72:            o.ple_io = args.next("--ple-io");
83:        if (o.ple_io != "direct" && o.ple_io != "ram") {
84:            basalt::log::error("basalt hy4flash", "--ple-io %s: direct (the default) or ram", o.ple_io.c_str());
```

### Why `ram` by default, and `direct` as "pass nothing"

- **`ram` by default.** It is what `./run` does for Flash-Next's table on the same NFS mount, with a
  recorded boot (Plan 13 tracker, Evidence row 11: "PLE table locked in RAM (--ple-io ram) in 0.4 s").
  It replaces a per-token dependency on a cache staying warm with one sequential read at start.
  Rejected: leaving `direct` the default and documenting the flag — the default is what stalled.
- **`PLE_IO=direct` passes no flag.** `direct` is the engine's default, so saying nothing means the
  same on v0.6.0 — and it is the only form an image older than v0.6.0 accepts, which keeps
  `IMAGE_OVERRIDE=…-400b411 PLE_IO=direct ./run-hy4` working as a rollback. Rejected: passing
  `--ple-io direct` as `./run` does — an older engine refuses the flag itself, not its value.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| The flag | Hy4-flash takes `--ple-io direct` (the default) or `ram` from v0.6.0 (#841); any other value is an error at start | `src/models/hy4flash/adapter.cpp:71-86`, `model.cpp:126` at `111b050`; changelog 0.6.0 § *Other models* |
| What `ram` does | "`--ple-io ram` maps the table at start (reserving its RAM before the expert tier is sized) and locks it in RAM once the experts load (or touches it into the OS page cache when locking is refused)" | `vendor/basalt/docs/models/hy4-flash.md:54-56`; `model.cpp:239-241` (`open_ram(…, /*lock=*/false)`), `:271-276` (`lock_ram()`, the log line `Engram table %.2f GiB locked in RAM (--ple-io ram) in %.1f s`) |
| Its cost | the table's size in RAM, held while the server runs: the pack's `engram` section is 63,360,615,936 bytes — 59.01 GiB, which is the "59 GiB" of `./preload`'s header and the "63 GB" of `run-hy4`'s. Host RAM is 125 GiB; the last Hy4-flash boot put every expert in VRAM (77.84 GiB) | the pack's section table, read with `struct` (`"<8sIIQ40s"`, `"<64sQQ32s16s"`) 2026-11-28; `free -g` (125 total, 109 available); `README.md` Status. **Whether 59 GiB locked beside the model's own RAM fits is T2's to show** |
| Locking | the launcher already passes `--ulimit memlock=-1` | `run-hy4` `docker_args` |
| With buffered reads | the launchers' default `BASALT_BUFFERED_IO=1` and `--ple-io ram` already run together for Flash-Next (Plan 13 tracker, Evidence row 11); the comment at `model.cpp:237-238` names the case: "lock/touch in attach() after the expert tier's reads finish so buffered expert reads cannot evict unlocked Engram pages" | the row; the source |
| Gate step 4 today | asserts the opposite: `[[ $hy == *--ple-io* ]] && echo 'FAIL(dry:hy4) passes --ple-io'` | `RULES.md:471` |
| Gate step 5b | prints what the engine's own parser takes for the pack; today `pack flags ok (./run-hy4: hy4flash takes --max-context 362144 --kv fp16)`. **With `EXTRA_ARGS='--ple-io ram'` on the v0.6.0 image, before any edit: `pack flags ok (./run-hy4: hy4flash takes --max-context 362144 --kv fp16 --ple-io ram)`** — the control that failed on every older image now passes; `--ple-io disk` → `FAIL(pack-flags) ./run-hy4: --ple-io disk: direct (the default) or ram` | tracker Evidence row 1 |

### Rejected Claims

- **"`./preload` can be deleted."** Not on a flag's description. It also serves `PLE_IO=direct` and
  images before v0.6.0; T2 says whether the default path still needs it.
- **"The NFS stall is fixed."** It is fixed when a long prompt is answered from the NFS pack with no
  preload. Until T2 it is a flag the parser accepts.

---

## Step-by-Step Tasks

### T1: `PLE_IO` in `./run-hy4`, the gate, the README

**File**: `run-hy4`, `context/plans/RULES.md`, `README.md`

**What to do**: add the knob beside `KV` (default `ram`; `ram` | `direct`, anything else refused);
`ram` appends `--ple-io ram` after `--kv`, `direct` appends nothing; the `== mode:` line names it;
the header prose and the NFS note say what is true now (with `ram` the table is read once at start
and held; the per-token note is for `direct`). Gate step 4: the default dry run must carry
`--ple-io ram`, `PLE_IO=direct` must carry no `--ple-io`, `PLE_IO=disk` must be refused. Step 5b's
prose: the `--ple-io` negative control now fires for `./run-ink` only.

**Before** (`run-hy4`, serve words):
```bash
  --kv "$KV"
  --parallel "$PARALLEL"
```

**After**:
```bash
  --kv "$KV"
)
[[ $PLE_IO == ram ]] && serve_args+=(--ple-io ram)   # direct is the engine's default: pass nothing
serve_args+=(
  --parallel "$PARALLEL"
```

**Verify**:
```bash
shellcheck -x run-hy4
DRY_RUN=1 ./run-hy4 | grep -o -- '--kv fp16 --ple-io ram --parallel 1'          # → the words, in that order
PLE_IO=direct DRY_RUN=1 ./run-hy4 | grep -c -- --ple-io                         # → 0
PLE_IO=disk DRY_RUN=1 ./run-hy4; echo $?                                        # → a refusal naming the knob; non-zero
<gate step 5b>   # → pack flags ok (./run-hy4: hy4flash takes --max-context 362144 --kv fp16 --ple-io ram)
EXTRA_ARGS='--ple-io disk' <gate step 5b>                                       # → FAIL(pack-flags) ./run-hy4: … --ple-io disk …
# + the full project gate 1–6 with 5b, on the v0.6.0 image
```

**Expected observation**:
- **Confirms if**: step 5b's line for `./run-hy4` ends `--ple-io ram` — the v0.6.0 engine's own
  parser, reading the real Hy4-flash pack, takes the flag; the control with a bad value fails.
- **Refutes if**: 5b prints `FAIL(pack-flags) ./run-hy4: unknown argument: --ple-io` — then the
  image is not v0.6.0's, or the flag is not reachable through the server's parser.
- **Within noise if**: n/a — parser checks.

**Commit**: `[basalt][P17][T1][run-hy4] hold the Engram table in RAM: PLE_IO=ram by default`

### T2: Owner boot from NFS, no `./preload`, a long prompt

**File**: tracker Evidence; a pointer in Plans 11 and 12's trackers

**What to do**: **Owner**: `docker stop basalt`, `./run-hy4` (no `./preload` first), then a request
whose prompt is at least 14,150 tokens — the length that stalled on 2026-11-20. The agent reads
`docker inspect`, `docker logs` and the engine log and sends nothing itself.

**Expected observation** *(written before the boot)*:
- **Confirms if**: the engine log has `Engram table <N> GiB locked in RAM (--ple-io ram) in <S> s`;
  the load completes with every expert where the last boot had it; the long prompt finishes with
  `end=stop` at a prompt rate in the thousands of tok/s, not 53.
- **Refutes if**: the log says `loaded (not locked)` (then the table sits in a page cache that can
  be evicted, and `./preload`'s caveat still applies); the start fails for RAM, or experts move
  from VRAM to RAM or disk to make room; the long prompt stalls.
- **Within noise if**: the load is slower than the 105.8 s of 2026-11-20 by about the time 59 GiB
  takes to read from NFS — that read is the point. Record it.

**Commit**: `[basalt][P17][T2][boot] record the owner's Hy4-flash boot with the table in RAM`

### T3: Harvest and close

**File**: `README.md`, `context/distilled.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: say what T2 showed about `./preload` (needed only for `PLE_IO=direct`, or still
useful to shorten the start); the table's real size and lock time; the RAM the server holds. Then
`git mv` to `completed/`, SERIES done.

**Commit**: `[basalt][P17][close] Hy4-flash Engram table in RAM: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `run-hy4` | the `PLE_IO` knob, the flag, prose | P0 |
| `context/plans/RULES.md` | gate step 4's Hy4-flash assertions; step 5b's control prose | P0 |
| `README.md` | the knob table, § *Prerequisites*, the Status line | P1 |
| `context/plans/SERIES.md` | bookkeeping | P1 |

---

## Open Questions / Risks

1. **Risk: 59 GiB locked in RAM changes what else fits.** The engine reserves it "before the expert
   tier is sized", so on a machine where experts spill it could push them out of RAM. Here every
   expert was in VRAM. *Mitigation*: T2 reads the placement lines; `PLE_IO=direct` is the way back.
2. **Risk: the start gets slower** by one 59 GiB read from NFS when cosmo's page cache does not hold
   the table. *Mitigation*: recorded at T2; `./preload` still exists to warm it ahead of time.
3. **Risk: T1 lands on an image that has not booted Hy4-flash at all** (the last Hy4-flash boot was
   v0.5.0's, 2026-11-20). T2 is then the first boot of four releases at once. *Mitigation*: a
   failure there is read against Plan 16's change list before this plan's flag is blamed;
   `PLE_IO=direct ./run-hy4` separates the two.

---

## Verification Checklist

- [x] T1: gate step 5b prints `pack flags ok (./run-hy4: hy4flash takes --max-context 362144 --kv fp16 --ple-io ram)` on the v0.6.0 image; `PLE_IO=direct` passes no `--ple-io`; a bad value is refused by the launcher and, through `EXTRA_ARGS`, by the engine *(2026-11-28, tracker Evidence row 2)*
- [ ] T2: the engine log's `Engram table … locked in RAM` line and a finished prompt of 14,150 tokens or more are quoted in the tracker
- [ ] T3: each harvested fact is in the file the tracker names, re-read after writing
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
