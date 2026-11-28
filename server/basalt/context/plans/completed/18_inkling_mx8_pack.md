# Plan 18 — Inkling 2 Mini on v0.6.0: refuse a pack its decode cannot run, then serve the MX8 pack

> **Status**: done
> **Created**: 2026-11-28
> **Depends on**: Plan 16 T2 (the v0.6.0 pin and image) and its T3 finding; Plan 14 (`./run-ink`, its pack checks and gate assertions)
> **Goal**: `./run-ink` on the pinned image either serves Inkling 2 Mini with requests answered or refuses before starting, with the reason and both ways out — never a server that loads and fails every request.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: The Inkling pack in use (`Inkling-2-Mini-NVFP4-q8.basalt`, from v0.5.5) cannot be decoded
by v0.6.0. First make the launcher say so before it starts anything; then, once the owner has
downloaded upstream's current pack, make that the default and boot it.

**Deliverables**:
1. `pack_expert_types` in `lib/common.sh`; `run-ink` refuses a pack with an expert format other than
   NVFP4 or MXFP8 on the pinned image, reports it in a dry run, and lets it through with a note when
   `IMAGE_OVERRIDE` names an older image; gate step 4 asserts all three.
2. After the owner's download: `run-ink`'s default pack is `Inkling-2-Mini-NVFP4-MX8.basalt`, its
   hash checked against the model card's; gate and README follow; one owner boot with requests answered.
3. Harvest.

**Estimated effort**: Small (2 h of agent work; the owner's download and one boot).

---

## Scope

**In**: `lib/common.sh` (one reader), `run-ink` (the check; at T2 the default pack), the gate's step 4
in `RULES.md`, `README.md`, plan bookkeeping, `context/` harvest.
**Out**: downloading anything (the owner's); converting a pack; `./run`, `./run-hy4`; `KV=int8`,
`PARALLEL` above 8 and a KV-pool knob for `./run-ink` (Plan 16's Follow-ups); deleting the old pack
from noir (the rollback image still serves it; the owner's file).

---

## Context

On 2026-11-28 the owner booted `./run-ink` on the v0.6.0 image and pasted the result: the engine
loads, then every request fails and the server restarts the engine, in a loop.

### Pre-Identified Bug/Issue

The owner's server output (first of five identical rounds):

```text
[server] loaded   17.1GiB 2.3s  cuda0=16.2GiB ram=0.9GiB
[server] engine running again
[server] weights  loaded, ctx=362144 images=on
[server] thinking budget 180394 tokens, output cap 240525 (answer-room auto)
[server] warning: the engine ended (no exit status), last error in its log: basalt: error: inkling2 experts_gate_up: the experts' formats or shape (the next request restarts it, log /home/ubuntu/.cache/basalt/2b08fb19f5761911/engine.log)
[server] s1 done  pp=19012/0c  tg=0  end=error
```

The check that throws (`vendor/basalt/src/models/inkling2/kernels/experts.cu:170-175` at `111b050`):

```cpp
void check_call(const ExpertCall& e, const char* what) {
    const bk::NativeExpertLayout& L = e.L;
    const bool fmt = (L.gu_type == xt::kNvfp4 || L.gu_type == xt::kMxfp8) && L.d_type == L.gu_type && L.up_type == L.gu_type;
    if (!fmt || L.n_embd != kWidth || L.n_ff != kFf || e.n_expert > xt::kMaxGroups || e.pairs <= 0 || e.pairs > kMaxPairs)
        throw std::runtime_error(std::string("inkling2 ") + what + ": the experts' formats or shape");
}
```

and what the pack holds (its `experts.layout` section; the columns are `layer gu_type d_type offset
blob_bytes`, and `src/kernels/cuda/expert_tile.cuh:36` gives `kNvfp4 = 40, kMxfp8 = 46`):

```text
19 40 40 10892908544 4478992
20 8 8 11466219520 8460288
21 8 8 12549136384 8460288
22 8 8 13632053248 8460288
23 8 8 14714970112 8460288
```

Type 8 is Q8_0. The decode path has one caller of the routed experts, `session.cpp:1631`, and it
goes through this check; at v0.5.7 the same step called `bk::native_expert_grouped`, which took any
format (Plan 16 tracker, Evidence row 12).

### Why a launcher check, and why keyed on `IMAGE_OVERRIDE`

- **Refuse at the launcher.** This project's launchers already refuse a pack the engine would
  reject — another model's (Plan 11), a file still downloading (Plan 14) — "by name, not at the
  engine". Here the engine does not even reject at start: it loads, binds the port and fails per
  request, so a client sees a server that is up. Rejected: a README warning alone.
- **Read the pack, not its name.** The format of each layer's experts is in the pack's own
  `experts.layout` section, 791 bytes of text. Rejected: matching `q8` in the file name.
- **`IMAGE_OVERRIDE` set means "the owner chose the image".** The pinned engine (v0.6.0 and whatever
  follows it) cannot decode such a pack; an older image can, and `IMAGE_OVERRIDE` is how one is
  asked for. So: no override → refuse (a dry run reports and goes on, as `refuse_busy` does, because
  the dry run is a gate step); override → a note, and the run proceeds. Rejected: comparing engine
  versions — the image carries a commit, not a version, and a table of commits in a launcher is a
  second pin to keep.
- **A pack with no `experts.layout`, or one that cannot be read, passes.** The check refuses what it
  can show; the gate's synthetic packs have no such section.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| The failure | five engine starts in 50 s, each loads, none finishes a request; `pp=19012/0c  tg=0  end=error` | the owner's paste; `storage/cache/basalt/2b08fb19f5761911/engine.log:3691-4775` |
| Formats v0.6.0's decode takes for Inkling's routed experts | 40 (NVFP4) and 46 (MXFP8), with `d_type == gu_type` | the source above |
| The pack in use | `Inkling-2-Mini-NVFP4-q8.basalt`, 19,734,300,551 bytes, sha256 `f7b4e5f8…3787`; layers 0–19 `40 40`, layers 20–23 `8 8` | `experts.layout`, read with `tools/model_file.py` 2026-11-28; Plan 14 tracker Evidence row 7 |
| It runs on v0.5.7 | 248 requests, 2026-11-25 to 2026-11-28 | Plan 15 tracker, Evidence row 10 |
| Upstream's current pack | `Inkling-2-Mini-NVFP4-MX8.basalt`: 19,606,374,189 bytes, sha256 `28ec70723feaa037942a02f55b9d5e898276f3e62a3b1fa083745f932a041b99`; "Routed experts, layers 20 to 23: the release's MXFP8 codes"; needs Basalt "0.5.6+" | `[CARD]` `huggingface.co/api/models/jesdga/Inkling-2-Mini-Basalt/tree/main` and the model card, through a fetch tool, 2026-11-28 (size and `lfs.oid` are JSON fields; the version is a table cell); the same hash in `vendor/basalt/docs/models/inkling2.md:7-8` |
| The old pack is no longer published | the repository lists one `.basalt` file, the MX8 one | `[CARD]`, the same listing |
| Upstream's guide still says | "`Inkling-2-Mini-NVFP4-DQ8.basalt` (19.7 GB) stores layers 20 to 23 as Q8_0 … Either loads." | `vendor/basalt/docs/models/inkling2.md:19-21` at `111b050` — true of the load, not of a request |
| Where `./run-ink` checks its pack | completeness at `run-ink:110-115`, architecture at `:117`; the image is chosen later, in the host checks | `run-ink` |
| Gate step 4 | writes its own packs with `mkpack` (one `meta` section); runs with `IMAGE_OVERRIDE` exported | `RULES.md` step 4 |

### Rejected Claims

- **"v0.6.0 is broken for Inkling."** Not shown: one pack form is. Upstream's checks ran on packs
  with native experts. Whether the MX8 pack serves here is T2's boot.
- **"Our patch or the launcher edits caused it."** The error is thrown by a format check on data
  that is in the pack; the same launcher words served on v0.5.7 an hour before.

---

## Step-by-Step Tasks

### T1: `./run-ink` refuses a pack whose experts the pinned engine cannot decode

**File**: `lib/common.sh`, `run-ink`, `context/plans/RULES.md`, `README.md`

**What to do**: `pack_expert_types <pack>` prints the distinct format numbers in columns 2 and 3 of
the pack's `experts.layout` (nothing when the section is absent or unreadable; it never fails its
caller). In `run-ink`, after the architecture check: any number other than 40 or 46 is a pack the
pinned engine cannot decode. With `IMAGE_OVERRIDE` empty: `die` naming the layers' formats, the MX8
pack with its `hf download` line, and the rollback image — or, in a dry run, one `== (DRY_RUN) a
real run would refuse:` line. With `IMAGE_OVERRIDE` set: a `== note:` and the run goes on. Gate
step 4: `mkpack` learns an optional layout; three assertions on a synthetic pack with a Q8_0 layer
and one on a pack with only 40 and 46.

**Verify**:
```bash
shellcheck -x run-ink lib/common.sh
bash -c 'source lib/common.sh; pack_expert_types /mnt/noir/scratch/ai/llm/models/vllm/jesdga/Inkling-2-Mini-NVFP4-q8.basalt'   # → 8, 40
DRY_RUN=1 ./run-ink 2>&1 | grep 'would refuse'                                   # → names Q8_0 and the MX8 pack
IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 DRY_RUN=1 ./run-ink | grep '== note'   # → the note; exit 0
# + the full project gate 1–6 with 5b
```

**Expected observation**:
- **Confirms if**: the real old pack is reported in a dry run and refused in a real one (shown with
  a docker stub on `PATH`, never a real start), passes with a note under `IMAGE_OVERRIDE`, and the
  gate's four assertions hold; step 5b still prints four `pack flags ok` lines.
- **Refutes if**: the check fires on a pack with native experts, or on the gate's packs with no
  layout section.
- **Within noise if**: n/a.

**Commit**: `[basalt][P18][T1][run-ink] refuse a pack whose experts the pinned engine cannot decode`

### T2: The MX8 pack — the owner's download, the new default, a boot

**File**: `run-ink`, `context/plans/RULES.md`, `README.md`, tracker Evidence

**What to do**: **Owner**, on noir, in the directory the packs live in:
`hf download jesdga/Inkling-2-Mini-Basalt Inkling-2-Mini-NVFP4-MX8.basalt --local-dir .`
Agent, when the file is whole under its own name: `sha256sum` against the card's, its
`experts.layout` (wanted: 40 and 46 only), then the default `PACK` in `run-ink`, the gate's
`ink-default` assertion and the README's pack lines. **Owner**: `./run-ink`, requests from the
owner's client. Agent reads the logs.

**Expected observation** *(written before the boot)*:
- **Confirms if**: the hash is the card's; the engine loads and requests finish with `end=stop`.
- **Refutes if**: the same `experts_gate_up` error, or another per-request failure — then the fault
  is in v0.6.0's Inkling path on this card, and the rollback image is the answer until upstream moves.
- **Within noise if**: load time and rates differ from v0.5.7's with the old pack (Plan 15 tracker,
  Evidence row 10); a different pack and engine, one client. Record them.

**Commit**: `[basalt][P18][T2][pack] serve the MX8 Inkling pack by default; record the boot`

### T3: Harvest and close

**File**: `context/distilled.md`, `context/pitfalls.md`, this plan + tracker, `SERIES.md`

**What to do**: `pitfalls.md`: a pack can load and still not run — the gate's model-free steps check
flags, not formats; what to read before a repin (`experts.layout` against the decode kernel's check).
`distilled.md`: the two packs, their hashes, which engines serve which. `git mv`, SERIES done.

**Commit**: `[basalt][P18][close] Inkling 2 Mini on v0.6.0: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `lib/common.sh` | `pack_expert_types` | P0 |
| `run-ink` | the format check; at T2 the default pack | P0 |
| `context/plans/RULES.md` | gate step 4: `mkpack` with a layout, the assertions; at T2 `ink-default` | P0 |
| `README.md` | which pack, which engine; the check | P1 |

---

## Open Questions / Risks

1. **Risk: the check encodes one engine's rule** (40 and 46) and a later engine may take more or
   fewer formats. *Mitigation*: the rule is one line with the source file named beside it; a repin's
   pre-read now includes that file (T3's pitfall).
2. **Risk: T1 makes the default `./run-ink` refuse until T2** — the default pack is the old one.
   *Mitigation*: that is the point; the refusal prints both ways out, and the rollback image serves
   the old pack today.
3. **Question (the owner's): keep the old pack on noir after T2?** It is 19.7 GB and only the
   images before v0.6.0 can serve it. *How we'll settle it*: asked at T2; not deleted by an agent.

---

## Verification Checklist

- [x] T1: `./run-ink` on the old pack: refused for real, reported in a dry run, noted under `IMAGE_OVERRIDE`; a native-format pack and a pack with no layout pass; the full gate passes *(2026-11-28, tracker Evidence row 4)*
- [x] T2: the MX8 pack's sha256 is the card's; it is the default; a boot with finished requests is recorded *(2026-11-28, tracker Evidence rows 5 and 6)*
- [x] T3: each harvested fact is in the file the tracker names, re-read after writing *(2026-11-28, tracker Evidence row 7)*
- [x] All: the project gate (Rule A) passes on the final commit *(run before the close commit; its lines are in that commit's body)*
- [x] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
