# Plan 34 — Rename the launchers to the models' full names

> **Status**: in-progress
> **Created**: 2026-12-19
> **Depends on**: Plan 33 T2 (the seventh launcher and the last pointer arms); every launcher plan before it (01, 11, 14, 21, 30, 32, 33)
> **Goal**: each `./run*` launcher carries its model's full name, every live reference (the launchers' own pointers and help, the gate, README, the agent files) uses the new names, and every launcher's dry run prints the same docker command as before.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: The owner (2026-12-19), after a proposed before/after table: "I like these new names... do it, and make commits".

| Before | After |
|---|---|
| `./run` | `./run-qwen3.8-flash-next` |
| `./run-qwen4` | `./run-qwen4-35b-a3b` |
| `./run-hy4` | `./run-hy4-flash` |
| `./run-ink` | `./run-inkling2-mini` |
| `./run-deepseek` | `./run-deepseek-v4.1-flash` |
| `./run-m5` | `./run-mistral5-nano` |
| `./run-muse` | `./run-muse-glimmer1.5-30b` |

**Deliverables**:
1. T1: `git mv` of the seven files; every live reference rewritten; the gate (steps 1b, 2, 4, 5, 5b) on the new names; README, `CLAUDE.md`, `AGENTS.md`. One commit, because the gate cannot pass half-renamed.
2. T2: the name map harvested into `context/`; close.

**Estimated effort**: Small, one session. No owner step: no image, no boot (the docker command each launcher prints is unchanged, and that is the proof).

---

## Scope

**In**: the seven launchers, `lib/common.sh`, `preload`, `publish`, `Dockerfile` (a comment), `scripts/lock-deepseek-engram`,
`README.md`, `AGENTS.md` (which `CLAUDE.md` links to), `context/plans/RULES.md` (the gate and its prose), the resume commands of the open
trackers, `context/` harvest.
**Out**: closed and open plans' bodies and evidence, `SERIES.md`'s history lines, `context/distilled.md`, `pitfalls.md`,
`high_level.md` and `audit/`: dated records of what ran under the old names. They stay as written (RULES Rule B: history is
append-only; context House Style: a dated fact is superseded, not rewritten); T2's name map is how a reader finds the new name.
No symlinks for the old names (the owner took the table as is). Behaviour, defaults, flags: none change.

---

## Context

### Why

`./run` serves Qwen3.8-Flash-Next but reads as the generic launcher; the six others carry nicknames (`m5`, `ink`). Full names
say which model each serves without opening the file. No quant or pack in the names: each takes any pack of its model through
`PACK=`.

### What changes in behaviour

Nothing the engine sees. Messages that name a launcher (`serve it with ./run-m5 instead.`, `unknown option … (./run-m5 --help)`,
`PACK=<path> ./run-m5`) name the new file. `./run-qwen4-35b-a3b` execs `./run-qwen3.8-flash-next` where it exec'd `./run`.
Anything outside this repository that calls a launcher by its old name (the owner's shell history, scripts) stops working:
the owner's call, taken with the table.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| Files with a live reference | the seven launchers, `lib/common.sh`, `preload`, `publish`, `Dockerfile`, `scripts/lock-deepseek-engram`, `README.md`, `CLAUDE.md`, `AGENTS.md`, `RULES.md` | `git ls-files` over the tree but `completed/`, `audit/`, `vendor`, `grep -c` for the names, 2026-12-19 at `7830dc7` |
| The one call between launchers | `run-qwen4:38`: `exec "$HERE/run" "$@"` | `grep` |
| Dots in a file name | no gate step keys on an extension for these (1a/1b classify by shebang; shellcheck takes the names as given) | `RULES.md` steps 1a, 1b, 2 |
| Before-state | the dry runs of all seven (and `--single` of `run`, `run-qwen4`, `run-m5`, `run-muse`), `--help` of six, and the six pointer launchers on four real packs: 41 files | captured to the agent's scratch, 2026-12-19, before any edit |

---

## Step-by-Step Tasks

### T1: Rename, rewrite the live references, gate on the new names

**File**: the seven launchers (`git mv`), `lib/common.sh`, `preload`, `publish`, `Dockerfile`, `scripts/lock-deepseek-engram`,
`README.md`, `CLAUDE.md`, `AGENTS.md`, `context/plans/RULES.md`, the open trackers' resume commands

**What to do**: `git mv` each; rewrite `run-(qwen4|hy4|ink|deepseek|m5|muse)` and `./run` (not followed by `-` or a word
character) to the new names in the in-scope files; by hand, the bare word `run` where it names the file (1b's identity list,
step 2's comment, 1b's count prose) and `"$HERE/run"`.

**Verify**:
```bash
# the 41 before-captures against the same commands under the new names, the names mapped back: no difference but launcher names
for each: diff <(sed 's/<new>/<old>/g' after/X) before/X
# + project gate 1–6 with 2c and 5b: PRODUCT_B=12, the identity list on the new names, eight `pack flags ok` lines
# + controls: a launcher missing from the identity guard → FAIL(1b); EFFORT=high over step 4 → FAIL(dry:…)
```

**Expected observation**: every diff empty after mapping the names back; the gate's `pack flags ok` lines name the new files;
no old name left in an in-scope file (`grep`). Refuted by any other difference in a docker command or a `FAIL`.

**Commit**: `[basalt][P34][T1][run] rename the launchers to the models' full names`

### T2: harvest and close

**File**: `context/distilled.md` (the name map, dated), `context/high_level.md` if it names a launcher as current, SERIES, `completed/`

**Commit**: `[basalt][P34][close] launchers renamed to the models' full names`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| the seven launchers | `git mv`, their own names and pointers | P0 |
| `context/plans/RULES.md` | the gate on the new names | P0 |
| `README.md`, `CLAUDE.md`, `AGENTS.md` | the names | P1 |

---

## Open Questions / Risks

1. **Risk: a caller outside the repository uses an old name.** Accepted by the owner; T2's map is the lookup.
2. **Risk: the bare word `run` is also English and docker's verb** ("a real run would refuse", `docker run`). *Mitigation*: no
   blind rewrite of `run`; only the file-naming spots, by hand, and the grep after shows what is left.

---

## Verification Checklist

- [x] T1: the before/after dry runs differ only in launcher names; gate 1–6 with 2c and 5b pass on the new names; no old name in an in-scope file
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
