<!-- hands-plan:v1 2026-11-04 -->
# Plans — Rules & Conventions

> **Read this file in full before writing a plan, a tracker, or any code for a plan.**
> **This file wins** over a root `AGENTS.md`/`CLAUDE.md`, a plan, or a habit that disagrees.
> Sections marked `<!-- hp:… -->` come from the `hands-plan` skill. The plan-gate rows and the
> project gate belong to this project; in the other skill sections, project-specific text lives
> under a `#### Project addendum` heading — an addendum may tighten a rule, never loosen it.

---

## When Does a Change Need a Plan? <!-- hp:plan-gate -->

| Change | Plan? |
|---|---|
| A typo, a comment, a doc fix, a constant tweak, a one-file obvious fix | **No.** Do it, verify (Rule A), commit. |
| A pin change in `versions.env` (the Basalt commit, the CUDA base image tag or digest) | **Yes.** A Basalt bump can rename or drop a flag (upstream keeps no shims) or change output numerics; the plan says what the release notes changed and re-boots. |
| A Dockerfile or build-flag change (`CMAKE_CUDA_ARCHITECTURES`, `-march`/AVX-512, `WERROR`, what ships beside `bin/`) | **Yes.** A build that compiles can still miss `data/profiles` or emit the wrong SASS; the plan names how the built image is proven. |
| A default in `./run-qwen3.8-flash-next` or the generated `basalt_config.json` (expert cache, prefill, KV format, spec depth, parallel slots, memory floors) | **Yes.** It changes what every boot does; the plan records the before/after it was chosen on. |
| A new model pack or launcher profile | **Yes.** A pack Basalt cannot load (e.g. a `.ninfer` file) must fail fast in `./run-qwen3.8-flash-next`, not in the engine. |

When in doubt, write the plan. It is cheap; an unplanned multi-file change is not.

---

## Files & Naming <!-- hp:naming -->

- `NN_name.md` — the plan. Number is **at least two digits** (`01`…`99`) and keeps growing past
  `99` (`100_…`). snake_case name. **Never renumber a file that exists.**
- `NN_N_name.md` — a sub-plan of plan `NN` (e.g. `03_1_storage_schema.md`).
- `NN_name_tracker.md` — the paired tracker. Every plan has one.
- `SERIES.md` — dependency chain, status of every plan, and the **next free plan number**.
- `NN_example.md` + `NN_example_tracker.md` — the canonical skeletons. Copy them; never edit
  them to write a plan.
- `<TOPIC>_RULES.md` — optional series-scoped rules (see *Series-Scoped Rules*).
- `completed/` and `abandoned/` — closed plans (Rule C). Created by the first close.

Take the next number from `SERIES.md` and confirm it is unused across the active directory,
`completed/` and `abandoned/`. If they disagree, use the larger and fix SERIES.

---

## Plan Format <!-- hp:plan-format -->

Copy `NN_example.md`. It must open with the title, this metadata block, and the mandatory
header — in this order:

```markdown
# Plan NN — [Title]

> **Status**: pending | in-progress | blocked | done | abandoned
> **Created**: YYYY-MM-DD
> **Revised**: YYYY-MM-DD — what changed (optional; add one every time the plan is re-scoped)
> **Depends on**: Plan N | N/A
> **Goal**: One-sentence deliverable.
> **Agent**: implementation agent | ralph-loop | sub-agent

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.
```

Required sections, in order. A required section is never deleted: if it genuinely does not apply,
write `N/A — <reason>` under its heading. Sections marked *optional* may be left out.

| Section | Must contain |
|---|---|
| `## TL;DR` | **What** (one sentence), numbered **Deliverables**, **Estimated effort**. |
| `## Scope` *(optional)* | What is in, what is out, and: if the work must cross the line, stop and record a blocker in the tracker instead of expanding scope. |
| `## Context` | Why the plan exists. `### Pre-Identified Bug/Issue` with the **command that reproduces it and its verbatim output** (for a feature: the command showing today's behavior) — never a paraphrase. `### Why [Approach]` naming the rejected alternative. `### Key Facts` as a table with a **How confirmed** column (command + date, `path:line`, or "unconfirmed — confirm in T1"). `### Rejected Claims` *(optional)*: things that look like bugs but are not — "do NOT re-fix", with the evidence. |
| `## Step-by-Step Tasks` | One `### TN: [title]` per task with **File**, **What to do**, **Before/After** (when the edit is known at planning time; otherwise name the target symbol and the evidence source), **Verify** (the command that exercises *this task's* change + expected output, then the project gate — mandatory), **Expected observation** (mandatory on measurement/investigation tasks: what would confirm, what would refute, what counts as noise — written *before* running anything), and **Commit** (the message, per Rule B). Large plans group tasks into **waves**, each with a stated exit gate. |
| `## Critical Files` | Table `File \| Change \| Priority` — `P0` blocking, `P1` important, `P2` nice-to-have. |
| `## Open Questions / Risks` | Numbered. Each names the risk or question and its *Mitigation* / *How we'll settle it*. **Never delete one.** Resolve it in place (~~strike~~ + "RESOLVED (T3): …") or mark it `deferred — <reason>` at the moment it is deferred. |
| `## Verification Checklist` | One checkbox per task, each a **testable assertion with an observable result** — not a restatement of the task. Closers: findings harvested (Rule D); plan + tracker moved and SERIES updated (Rule C). **Tick a box only against evidence you produced.** An untickable box stays unticked with a note saying why. |

---

## Tracker Format <!-- hp:tracker-format -->

Copy `NN_example_tracker.md`. Sections: **Overview** (percent complete as `N% (X/Y)`, start
date, where evidence lives), **Resume Instructions** (numbered — what to read, environment,
ordering constraints, commit format), **Open Unknowns** *(optional)*, **Progress**, **Evidence**
*(required when the plan produces numbers or live checks)*, **Notes / Deviations**,
**Follow-ups**.

- Task status values: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid`.
  `blocked`, `skipped` and `invalid` always carry a reason in the row's Notes cell.
- Record negative and inconclusive results ("tried X, no measurable effect, 3 runs"). They stop
  the next session from repeating the work.
- **Notes / Deviations** is where a plan premise that turned out wrong is written down. Be blunt.
- A row never records its own commit hash — the row lands in the same commit (Rule B). The
  commit format makes the commit findable instead.
- When the first task starts: plan `Status` → `in-progress`, the SERIES row → `in-progress` and
  listed under *Currently Active*, tracker `Start date` set — all in that task's commit.

---

## Per-Task Execution Rules

These apply to **every task** (T1, T2, …). They are not optional.

### Rule A — The verification gate <!-- hp:gate -->

A task is verified when you have **observed the change working**, not when it compiles and not
when the diff looks right. Reading the diff is not verification.

1. Run the project gate below after every task. It must exit 0 with zero errors and zero warnings.
   Fix warnings before marking anything done.
2. Know what the gate cannot see. Exercise the behavior the task changed — run it, hit it,
   render it, measure it — and record what you observed in the tracker.
3. Prove the thing you tested is the thing you built — that the new build actually loaded.
   A binary, image or driver that never ran "passes" every test.
4. Anything a human sees (UI, output, logs) must be **looked at**, not inferred from a passing
   build.
5. **Keep the gate current.** A task that adds behavior the gate should exercise (a flag, a mode,
   an endpoint) updates the project gate in the same commit.
6. **Never mark a task `done` on unverified work.**

#### Project gate <!-- hp:gate-project -->

There is **no compiler here and no CI**. This project is bash scripts, a Dockerfile, a pin file
and generated config that drive a C++/CUDA engine it does not contain
([jesdga95/basalt](https://github.com/jesdga95/basalt), built inside the image). A launcher typo
is a server that never boots; a flag Basalt renamed is a refusal at boot (upstream keeps no
aliases); a wrong default is a slower server that still answers. So the per-commit gate is
mechanical, needs **no GPU and no model load**, and runs before every commit, from the project
root (`server/basalt`).

Every step reports **pass / fail / skip**, and **skip is not pass**: no task is `done` on a run
where an applicable step was skipped.

**Named carve-out — owner-only steps (the only permitted skip).** Steps **3–6** are owner-run on this
host, per § *Prerequisites* (an agent session here is not in the `docker` group). A task may be marked
`done` with 3–6 skipped **only** when all four hold. Conditions (3) and (4) are **machine-checked and
pasted, never asserted**, because a condition an agent restates in prose is a condition it grades itself.

**(1) Name them.** The commit message and the tracker row name *which* steps were skipped and why, in the
established form: `Gate 1a/1b/1c/2 pass, 3–6 docker-blocked (owner)`.

**(2) No retroactive reclassification, across commits.** The step must already be listed owner-only in
§ *Prerequisites* in a commit **strictly earlier** than the first commit that invokes this carve-out for
that step — an edit made minutes earlier in the same session does not count, or the clause defeats itself.
This is verified **once per plan, not per commit**, because a per-commit date comparison across two
`git log -S` lists is the condition agents silently recall instead of run. The plan's § *Gate status* block
records the pair as data — `owner-only listing: <sha> · first invocation: <sha>` — and every later commit
cites that line. Re-derive only if the listing line itself is ever edited
(`git log --oneline -S'owner-run' -- context/plans/RULES.md` must still predate
`git log --oneline -S'docker-blocked'`).

**(3) Diff scope, pasted.** The commit must touch nothing any blocked step could exercise; the surface is
**whatever the printed `PATTERNS=` line names** — that line is the authority for what was checked, and the
prose here is only a gloss on it. Run it against the **staged** set, because the evidence has to be in the
commit's own message and an unsaved commit cannot be `git show`n:

```bash
# PRE-COMMIT twin — run staged, this is the block that goes in the evidence file
# Run from the project root with diff.relative unset/false (see below): the strip assumes
# monorepo-root-relative output.
PAT='^(run|build|Dockerfile|Dockerfile\.dockerignore|versions\.env|lib/|models|\.gitignore)'
W=/tmp/opencode/scope-$$-$(date +%s).txt      # per-run name: a fixed path lets two sessions overwrite
git diff --cached --name-only | sed -n 's|^server/basalt/||p' | grep -v '^$' > "$W"
echo "FILES=$(grep -c . "$W") SCOPE_HITS=$(grep -Ec "$PAT" "$W")"
echo "PATTERNS=$PAT"
rm -f "$W"                                     # throwaway; the evidence is the printed line, not the file
```
**Where it goes:** the three printed lines go into the active plan's `wave<N>/` file (raw output belongs
there, never in a tracker — `context/AGENTS.md`); the commit message and the tracker row quote only the
single `FILES=… SCOPE_HITS=…` line. After committing, re-run the same check against the **commit object**
(`git show --name-only --format= <sha>` in place of `git diff --cached --name-only`) and confirm the numbers
match — that pair is the guard against a staged set that differed from what landed, and this rule's own
first invocation did exactly that (`aab418e`: `FILES=3 SCOPE_HITS=0` staged, identical from the object).

**Required: `SCOPE_HITS=0` AND `FILES>=1`.** `FILES=0` means nothing was staged — or the producer was
mis-run — and is a **FAIL, not a pass**: `SCOPE_HITS=0` over an empty file list is all-green-from-absent-input,
the failure § 6a caught in its own checker. The floor is reachable by accident in three ordinary ways (running
this *after* committing, running it after `git commit -a`, running it after a `git reset`), and by one
configuration: **`git config diff.relative` true makes `git show --name-only` print cwd-relative paths, so the
`sed -n 's|^server/basalt/||p'` matches nothing and the block prints `FILES=0`** — verified, not reasoned:
forcing `diff.relative=true` turns `aab418e` from `FILES=3` into `FILES=0`. Run from the project root, or
check the config. Without the floor that misconfiguration would read as a green. Four things this producer had
to be rebuilt over before it was believed, recorded so nobody re-breaks them: `git show --name-only` prints
**monorepo-root-relative** paths, so an unanchored-then-stripped `^run` matches nothing and a real launcher
commit scores `SCOPE_HITS=0` — verified: `b2e5fa4` "[T3][run] add ./run-qwen3.8-flash-next" scored 0 until the
`sed -n 's|^server/basalt/||p'` was added, then 1, which is a **fails-open** on precisely the class the rule
exists to catch; `PATTERNS` must name **paths that exist here**, and an earlier draft listed
`serve/config.py`, not a tracked path in this project at all (`git ls-files | grep -c '^serve/config'` → 0)
— the phantom-path trap of `pitfalls.md` item 15 inside the scope rule itself; `FILES=` counts files **inside
`server/basalt/`** and can be one less than `git show --stat` (`9a56c8d` is 14 there, 13 here, the difference
being the monorepo's own `context/pitfalls.md`); and **`vendor/` is deliberately absent from `PATTERNS`
because it is untracked, ignored** — `server/basalt/.gitignore` line 1 is `/vendor/`, `git check-ignore -v
vendor/basalt` resolves to it, and the repo has **zero** mode-`160000` entries (`git ls-files -s | awk
'$1==160000' | wc -l` → 0), so no pin state can arrive as a `vendor/basalt` path. The pin itself is the
tracked `BASALT_SHA` line in `versions.env`, which `PATTERNS` does match. That omission is only safe while
line 1 of `.gitignore` says `/vendor/` — and **`.gitignore` is itself in `PATTERNS` for exactly that reason**:
the realistic way `PATTERNS` becomes incomplete is not a planned submodule conversion, it is someone editing
the ignore file, which is a scope-surface definition and therefore scope-relevant. `^\.gitignore` was added to
`PATTERNS` on 2026-11-05 after the gap was found; before it, `1eafda7` ("[P1][T1][pins] add Basalt dc047a…",
which edits `.gitignore` *and* pins) scored `SCOPE_HITS=3` where it should score `4`, and `5f8890d` scored
`1` where it should score `2` — so the addition has firing controls, it is not decorative. Keeping the reason
for the omission in prose still matters: an unexplained gap in a pattern list is what a later agent
"helpfully" narrows. **Contingency: if `vendor/basalt` is ever converted to a submodule or checked-in gitlink,
`PATTERNS` must gain `vendor/`** — and that conversion is itself a class-3/4 change, so it cannot be made
under this carve-out.
Verified under this `PATTERNS`: the seven Plan-02 T2 commits (`9a56c8d` `93b6bd5` `7822c1e` `6dbb312`
`0c7517d` `d388d17` `aab418e`) all score `SCOPE_HITS=0`; `b2e5fa4` and `4ca31ae` score `1`, `5f8890d` `2`,
`1eafda7` `4`.

**A commit that touches the surface cannot use the carve-out — and that is by design, so here is the
remedy.** Now that `\.gitignore` is on the surface, a commit editing it — even a scratch-hygiene line no
build step reads — scores `SCOPE_HITS>=1`, fails (3), and must be written `BLOCKED` with the task left
`in_progress`. It fails closed deliberately; the answer is not to argue the edit is harmless. Two legitimate
routes: **land it in a commit the owner runs gate 3–6 for** (the owner is in the `docker` group, so no
carve-out is needed at all), or **split it out** of the docs commit and hand that commit to the owner. The
reason the remedy is written down rather than left implied: an unexplained forced `BLOCKED` is what an agent
under deadline routes around, and smuggling one `.gitignore` line into an unrelated docs commit to recover a
green is exactly the outcome a published surface list exists to make impossible.

**(4) Behaviour class, selected and bound to (3).** Name which of the four classes the task changes —
**3** vendor management/build preflight, **4** image build, **5** boot and `./run-qwen3.8-flash-next` output and flags,
**6** `serve.*` imports inside the image — or `none`. **`none` is legal only when (3) printed
`SCOPE_HITS=0`**, which is what makes this condition checkable: it is a selection from a list RULES already
defines, tied to another condition's machine output, rather than a claim about what a hypothetical run
would have revealed. Rule A.6 ("never mark a task `done` on unverified work") is not waived by writing
`none`; it is the reason `none` requires the (3) evidence.

Anything outside these four conditions is a **fail**, not a skip: write the row as `BLOCKED` and leave the
task `in_progress`. The carve-out exists because steps 3–6 are genuinely unrunnable here, not because their
absence is harmless; that is why it is a list of conditions with paste-able evidence rather than a
permission. First invocation was `d388d17`, whose scope check is the `SCOPE_HITS=0` line above.

**1. Syntax + counts.** Files are classified by **shebang first, extension second** — `bash -n`
happily passes a Python file, and launchers have no extension. Pass: no `FAIL` line, the counts
match the expected numbers, `env ok` (or the stated `SKIP` before `versions.env` exists), and the
`INTERPRETER=` line is pasted with the output. That last one is **evidence, not a threshold**: no
version is *required*, but a gate whose python half ran under an interpreter nobody recorded cannot be
re-derived, and the version recorded here is the only place a moving toolchain stays visible.
**The line's presence is human-checked and deliberately unguarded** — no `FAIL` fires if a paste drops
it, because a guard that reddens a commit over a missing informational line trades a real risk (silent
degradation) for the worse one this series documents (a red that must be explained, so a red that gets
explained away). Rationale and the two other limits in `context/audit/wave0/t3-gate-and-checks.txt` § 6;
if the line is ever used as a *threshold*, it needs a guard first. **A paste without the line is therefore
not a step failure**: it is an incomplete evidence file, and the remedy is to re-paste, not to mark the gate
red. Do not infer redness from the absence of a `FAIL` that was never written.
**Expected counts — two sets, split on 2026-11-05 at Plan 02 T3** (decision recorded below):
**`13 b` product** (`lib/common.sh` from Plan 01 T1, `build` T2, `run` T3 (named `run-qwen3.8-flash-next` from Plan 34; the launchers below by their names when added, all renamed to the models' full names at Plan 34 on 2026-12-19), `publish` — added
2026-11-05 outside a plan, the owner's image publisher — from Plan 11 on 2026-11-20, `run-hy4-flash`
(T1, `4 b` → `5 b`) and `preload` (T5, → `6 b`), and from Plan 14 on 2026-11-21, `run-inkling2-mini` (T1,
→ `7 b`), and from Plan 21 on 2026-12-04, `run-qwen4-35b-a3b` (T5, → `8 b`), and from Plan 25 on 2026-12-07,
`scripts/loader-test` (T4, → `9 b`), and from Plan 30 on 2026-12-16, `run-deepseek-v4.1-flash` (T1, → `10 b`), and from Plan 32 on
2026-12-18, `run-mistral5-nano` (T1, → `11 b`), and from Plan 33 on 2026-12-19, `run-muse-glimmer1.5-30b` (T1, → `12 b`), and from Plan 35 on 2026-12-19, `run-two` (T1, → `13 b`), and from Plan 38 on 2026-12-23, `run-hy4-flash` removed (T1, → `12 b`), and from Plan 40 on 2026-12-28, `run-hy4.1-flash` (T1, → `13 b`); one Python file, `scripts/stand-in-packs`, is in neither count; no `.json`) and
**`5 b` audit helpers** (`context/audit/scripts/ledger-grid.sh`, `t2-census.sh`,
`t3-model-file-poc.sh`, `t3-census.sh`, `t3-inputs.sh`). Bump these when a file is added or removed on
purpose — a count that silently drops is the failure this step exists for. *(Moved `3 b` → `5 b` on
2026-11-05 with Plan 02 T3's census generator and input projection; both were `shellcheck -x` clean
**before** `git add`, which is the only reason 2b had anything to check — see the note at 2b. This line
is the **owner** of both numbers: cite it, do not restate it, per § *Rule E* item 7.)*

> **Citation form, and what this line actually owns.** Cite it as
> **`RULES.md` § *Project gate* → Expected counts**. "Expected counts" is a **bold prose label under
> the heading `#### Project gate`**, not a heading; a bare `§ *The gate*` or `§ *Expected counts*`
> resolves to nothing in this file, and both forms were in circulation until 2026-11-05. The same
> applies to **Prerequisites** below it. *(Not re-headed on purpose: promoting either to a heading
> renumbers a section Plan 01's completed files cite.)*
> **This line is the owner of the two COUNTS, not of set membership.** Membership is derived: 1b selects
> by class **and** path over `git ls-files`, and no assertion checks `AUDIT_B=5` — the enumeration
> above is illustrative, and 2b's printed file list is the machine check on who is in the set. A sixth
> audit script moves the live count against this number, and that is the drift 1b's identity guard
> exists to surface.

> **The helper-clause decision, 2026-11-05 (T3).** The clause above — "a third script added to this
> count should not be a third use of the clause: it should trigger the alternative… narrowing step 1a
> to the project's own launchers and linting audit helpers in their own task-local check" — **is now
> taken.** T3 added `t3-model-file-poc.sh`, which would have been the third use of the helper clause
> and would have pushed a single count from `5 b` to `6 b`. So: 1b now reports the **product** set and
> the **audit-helper** set separately, step **2** lints only the product set, and step **2b** lints the
> audit generators in their own check. Why this is the right fork rather than a convenience: step 2's
> stated purpose is that *"the bash set is the whole product here"* — `run` and `build` are what boot a
> GPU server, and letting coverage-figure generators share that gate had already started to blur it
> (`t2-census.sh` and `ledger-grid.sh` emit numbers other plans cite, which is a different failure
> class from a launcher typo). Two consequences stated plainly, so neither reads as a loosening:
> **(i) both sets must be clean** — 2b is pass/fail like any other step, and an audit generator with a
> `FAIL` blocks its task; **(ii) 1a is deliberately *not* narrowed** — it still syntax-checks every
> tracked file, because dropping coverage to tidy a count is the wrong trade; 1a's scope and 1b/2's
> scope differ on purpose. Another audit script just moves `AUDIT_B` by one against the number that
> owner line carries, no clause needed. *(De-numbered 2026-11-05: this sentence used to hard-code "from
> 3 to 4", which was a second authority over the count directly above it and went stale the moment the
> count moved to 5. The hypothetical is the point; the digits were not.)*
>
> What the split did **not** do is catch anything, and the first version of this paragraph said
> otherwise. Step 2 before the split linted *every* tracked bash file, so a tracked `t3-census.sh`
> would have failed it exactly the same way. What caught that script's **9 shellcheck findings**
> (`shellcheck -x` exit 1, measured 2026-11-05, since linted clean) was running the linter on a file
> that was **not tracked yet**. That is the actual lesson, and it is a rule now: **lint a new script
> before you `git add` it**, because an untracked file is invisible to every step of this gate — 1a
> syntax, 1b counts and 2/2b all enumerate `git ls-files`. `t2-census.sh` and `ledger-grid.sh`, the two
> generators already tracked, are clean (`shellcheck -x` exit 0 each).

```bash
# 0 — name the interpreter this gate just ran. A prerequisite stated as an exact version in prose
#     fails closed when the environment moves; one the gate ECHOES cannot go stale silently. The
#     python halves of the audit generators (t3-census.sh's S14/S15 procedures) and every `python3 -c`
#     compile in 1a below run under this interpreter, so "which python3" is part of the record.
_py=$(python3 -c 'import sys;print(sys.version.split()[0])' 2>/dev/null || true)
_at=$(command -v python3 2>/dev/null || true)
echo "INTERPRETER bash=${BASH_VERSION:-MISSING} python=${_py:-MISSING} at=${_at:-MISSING}"
# 1a — syntax, over tracked files only (in-memory compile: no __pycache__ written).
#      NOT narrowed: every tracked file, both sets. See the decision note above.
git ls-files -z . | while IFS= read -r -d '' f; do
  case "$(head -n1 "$f" 2>/dev/null)" in   # 2>: a tracked symlink to a directory
    \#!*bash*|\#!*/sh) bash -n "$f" || echo "FAIL(bash) $f" ;;
    \#!*python*) python3 -c 'import sys; compile(open(sys.argv[1]).read(), sys.argv[1], "exec")' "$f" \
                   || echo "FAIL(py) $f" ;;
    *) case "$f" in
         *.sh)   bash -n "$f" || echo "FAIL(bash) $f" ;;
         *.py)   python3 -c 'import sys; compile(open(sys.argv[1]).read(), sys.argv[1], "exec")' "$f" \
                   || echo "FAIL(py) $f" ;;
         *.json) python3 -m json.tool "$f" >/dev/null || echo "FAIL(json) $f" ;;
       esac ;;
  esac
done
# 1b — the counts, so an empty file list can never read green. Two named sets: the audit
#      generators are excluded from PRODUCT_B and counted separately, per the decision above.
classify() { git ls-files -z . | while IFS= read -r -d '' f; do case "$(head -n1 "$f" 2>/dev/null)" in
  \#!*bash*|\#!*/sh) printf 'b\t%s\n' "$f"; continue ;; \#!*python*) printf 'p\t%s\n' "$f"; continue ;; esac
  case "$f" in *.sh) printf 'b\t%s\n' "$f" ;; *.py) printf 'p\t%s\n' "$f" ;; *.json) printf 'j\t%s\n' "$f" ;; esac
  done; }
TSV=/tmp/opencode/bashset.$$.tsv; AB=/tmp/opencode/auditb.$$.txt
classify > "$TSV"
# Each set is SELECTED by (class AND path). Never derive one set by subtracting a class-blind filter
# from a class-aware total: `AUDIT_B` used to filter on the path alone, so a `context/audit/scripts/gen.py`
# would have added 1 to AUDIT_B and 0 to TOTAL_B — PRODUCT_B silently under-counts (it can go
# negative), and the *audit* half goes falsely green, since 2b's set shrinks while its number does not.
grep $'^b\t' "$TSV" | cut -f2 | grep '^context/audit/scripts/' > "$AB"
PRODUCT_B=$(grep $'^b\t' "$TSV" | cut -f2 | grep -vc '^context/audit/scripts/')
AUDIT_B=$(grep -c . "$AB")
echo "PRODUCT_B=$PRODUCT_B AUDIT_B=$AUDIT_B TOTAL_B=$((PRODUCT_B+AUDIT_B))"
# IDENTITY GUARD. `git ls-files` prints **cwd-relative** paths, so run this block from
# context/audit/ and the anchor above matches nothing: AUDIT_B=0 and PRODUCT_B=3 — the expected
# product number, printed over zero launchers. Reproduced 2026-11-05, not reasoned: from
# context/audit/ the paths are `scripts/t2-census.sh`, from the project root `context/audit/scripts/…`.
# No count can detect that; only naming the files can. This is a locally-owned sentinel — do not DRY
# it into a pointer at the expected-count line, because a sentinel replaced by a citation cannot fail.
for f in run-qwen3.8-flash-next run-inkling2-mini run-qwen4-35b-a3b run-deepseek-v4.1-flash run-mistral5-nano run-muse-glimmer1.5-30b run-hy4.1-flash run-two preload build lib/common.sh scripts/loader-test; do
  awk -F'\t' -v w="$f" '$2==w{g=1} END{exit !g}' "$TSV" || echo "FAIL(1b) missing product bash: $f"
done
# enumeration: the printed sets are the sets the two numbers count, per Rule A.4 "look at it"
echo '  product b:'; grep $'^b\t' "$TSV" | cut -f2 | grep -v '^context/audit/scripts/' | LC_ALL=C sort | sed 's|^|    |'
echo '  audit b:';   LC_ALL=C sort "$AB" | sed 's|^|    |'
grep $'^[pj]\t' "$TSV" | cut -f1 | sort | uniq -c
echo "CLASSIFIED=$(grep -c . "$TSV")"
rm -f "$TSV" "$AB"
# 1c — versions.env stays plain KEY=value: it is `source`d by the scripts and passed to
#      `docker build --build-arg`; a quoted value or trailing comment breaks one of the readers
if [ -f versions.env ]; then
  grep -nvE '^[A-Z][A-Z0-9_]*=[^[:space:]]*$|^[[:space:]]*#|^$' versions.env \
    && echo 'FAIL(env)' || echo 'env ok'
else echo 'SKIP(1c: no versions.env yet)'; fi
```

**2. shellcheck — product set only.** Pass: exit 0 and no output over the same bash set.
`shellcheck` 0.11.0 is
installed **user-local at `~/.local/bin/shellcheck`** (Plan 02 T0, 2026-11-05, official release
tarball sha256 `8c3be12b…`, verified by `--version` and by a negative control that had to fire
SC2115 — a tool's clean output is worthless until it has been shown to report something). The
`/usr/local/bin/shellcheck` this line recorded on 2026-11-04 **was gone** by 2026-11-05; see
`context/pitfalls.md`, "A gate prerequisite recorded in RULES.md can silently stop being true".
If it is missing the step is **fail**, not skip — the bash set is the whole product here.

**2b. shellcheck — audit generators.** Added 2026-11-05 (T3) with the 1b split; pass on the same
terms as step 2. These scripts publish coverage and census figures that later plans cite, so a lint
finding in one is a *correctness* signal, not cosmetics. What motivated the step is `t3-census.sh`:
9 findings at `shellcheck -x` exit 1 when it was about to be committed, which is why new scripts are
linted *before* `git add` — see the decision note above. (An earlier draft of this line blamed
`t2-census.sh` for arriving unlinted; that was false, it and `ledger-grid.sh` are exit 0, and the
sentence contradicted the decision note two pages back. Corrected 2026-11-05.)

```bash
# 2 — product bash set: run-qwen3.8-flash-next, run-inkling2-mini, run-qwen4-35b-a3b, run-deepseek-v4.1-flash, run-mistral5-nano, run-muse-glimmer1.5-30b, run-hy4.1-flash, run-two, preload, build, publish, lib/common.sh, scripts/loader-test (audit generators go to 2b)
git ls-files -z . | while IFS= read -r -d '' f; do
  case "$f" in context/audit/scripts/*) continue ;; esac
  case "$(head -n1 "$f" 2>/dev/null)" in
    \#!*bash*|\#!*/sh) printf '%s\0' "$f" ;;
    *) case "$f" in *.sh) printf '%s\0' "$f" ;; esac ;;
  esac
done | xargs -0 -r shellcheck -x && echo 'shellcheck ok (product)'
# 2b — audit generators. The list is named and its size asserted, because `git ls-files <path>` is
# cwd-dependent: run this from a directory where context/audit/scripts is not a path and it enumerates
# NOTHING, xargs -r runs nothing, and the step prints "ok" having linted zero files. A guard that only
# counts would not notice; naming the files does.
# Selected by CLASS as well as path (the same shebang-then-extension rule as step 2): the directory
# also holds python helpers, which shellcheck rejects with SC1071 and 1a already compiles.
AUD=(); NOTB=()
while IFS= read -r -d '' f; do
  case "$(head -n1 "$f" 2>/dev/null)" in
    \#!*bash*|\#!*/sh) AUD+=("$f") ;;
    \#!*) NOTB+=("$f") ;;
    *) case "$f" in *.sh) AUD+=("$f") ;; *) NOTB+=("$f") ;; esac ;;
  esac
done < <(git ls-files -z context/audit/scripts)
printf '  audit file: %s\n' "${AUD[@]}"
[ "${#NOTB[@]}" -ge 1 ] && printf '  not bash (1a compiles it): %s\n' "${NOTB[@]}"
if [ "${#AUD[@]}" -ge 1 ]; then
  printf '%s\0' "${AUD[@]}" | xargs -0 -r shellcheck -x && echo 'shellcheck ok (audit)'
else
  echo "FAIL(2b) enumerated 0 audit scripts — wrong cwd? (running this with an empty list would print \"ok\")"
fi
```

*(2b selected by path alone until 2026-11-05; the first tracked python helpers under
`context/audit/scripts/` — `t3-make-mutant.py`, `t3-paste-check.py`, Plan 02 T3 — failed it on SC1071, which is
a classification error, not a lint finding. It now classifies like step 2 and **names** what it skips, so a
bash script with a wrong shebang shows up in the `not bash` list instead of vanishing. This is a fourth
classifier copy: the "three copies" rule below now covers four.)*

**Four copies of the classifier exist** — 1a's `case`, 1b's `classify`, step 2's loop and 2b's loop (added
2026-11-05) — because each
gate step is a self-contained block meant to be pasted on its own, and hoisting one function into a
shared preamble would make step 2 unrunnable without step 1 first. That is a deliberate duplication and
it will drift if nobody watches: **when you change how a file is classified, change all four in the
same commit**, and say so in the message. The alternative (a sourced helper under `context/audit/`)
puts gate machinery outside the tracked launchers this gate exists to protect.

**2c. The pinned parser takes a call after a fence the thinking left open** (Plan 23 T1, 2026-12-04;
reworked by Plan 24 T1, 2026-12-05). Until v0.7.0 this step proved our `patches/0002` fixed that leak; upstream
fixed it in `d7a3f4e2d` and `0002` was retired, so the step now guards the fix on every pin.
`serve/frontend.py` is run by no other model-free step. This step exports `serve/`, `tools/` and `data/` (`data/flags.toml`, which the server reads from v0.8.0) of
`vendor/basalt` at `${GATE_2C_REV:-HEAD}` to two throwaway directories and applies the serve-side hunks of
`patches/*.patch` to one (`vendor/basalt` is not touched; a patch with no `serve/` hunk, like `0001`, is
skipped by `git apply --include`, and with no serve-side patch the two copies are the same). It then asks both
copies one question — a thinking whose closing fence line carries a quote, then a tool call, the shape that
lost the owner's calls on 2026-12-04 — and runs upstream's own fence tests on the patched copy. Pass: the one
line `parser ok (…)` and no `FAIL`. Needs `jinja2` for `python3` and a checked-out `vendor/basalt` (step 3
makes one); either missing is **fail**, not skip.
Negative control (run it when this step or a `serve/` patch changes): the same block with
`GATE_2C_REV=fb5945a` (the last pin without upstream's fix) → `FAIL(2c) the pinned parser sends the call as text`.

```bash
# 2c — the pinned serve/ (and any serve-side patches/*.patch on it) takes a call after a fence the thinking left open
if ! python3 -c 'import jinja2' 2>/dev/null; then echo 'FAIL(2c) python3 cannot import jinja2 (serve/frontend.py needs it)'
elif [ ! -d vendor/basalt/serve ]; then echo 'FAIL(2c) no vendor/basalt/serve — run PREFLIGHT_ONLY=1 ./build'
else
  T=$(mktemp -d); np=0; bad=0; R=${GATE_2C_REV:-HEAD}
  for d in plain patched; do mkdir "$T/$d"; git -C vendor/basalt archive "$R" serve tools data | tar -x -C "$T/$d"; done
  for p in patches/*.patch; do
    [ -e "$p" ] || continue; np=$((np+1))
    (cd "$T/patched" && git apply --include='serve/*' --include='tools/*' "$OLDPWD/$p") >/dev/null 2>&1 \
      || { echo "FAIL(2c) does not apply to serve/: $p"; bad=1; }
  done
  cat > "$T/probe.py" <<'PY'
import sys
sys.path.insert(0, ".")
from serve.frontend import OutputParser
CALL = "<tool_call>\n<function=write>\n<parameter=path>\nfile.txt\n</parameter>\n</function>\n</tool_call>"
THINK = 'The prompt says: "call it like\n```\nwrite(path="file.txt")\n```"\n\nSo I will call it.\n</think>\n\n'
p = OutputParser(thinking=True, tools=[{"name": "write", "parameters": {"properties": {"path": {"type": "string"}}}}])
evs = p.feed(THINK + "On it.\n\n" + CALL) + p.finish()
print("calls=%s tag_in_content=%s" % ([e.call.name for e in evs if e.kind == "tool_call"],
                                      "<tool_call>" in "".join(e.text for e in evs if e.kind == "content")))
PY
  plain=$(cd "$T/plain" && python3 -B "$T/probe.py" 2>&1); patched=$(cd "$T/patched" && python3 -B "$T/probe.py" 2>&1)
  tests=$(cd "$T/patched" && python3 -B -m unittest serve.tests.test_content_fences 2>&1 | tail -1)
  echo "  pinned ($R): $plain"; echo "  patched:   $patched"; echo "  serve.tests.test_content_fences (patched): $tests"
  [ "$plain" = "calls=['write'] tag_in_content=False" ] \
    || { echo 'FAIL(2c) the pinned parser sends the call as text: upstream fix d7a3f4e2d is missing or regressed (abandoned/23_tool_call_fence_patch.md)'; bad=1; }
  [ "$patched" = "calls=['write'] tag_in_content=False" ] || { echo 'FAIL(2c) the patched parser does not take the call'; bad=1; }
  [ "$tests" = OK ] || { echo 'FAIL(2c) serve.tests.test_content_fences fails on the patched copy'; bad=1; }
  [ "$bad" = 0 ] && echo "parser ok ($R, $np patches: pinned call, patched call, fence tests OK)"
  rm -rf "$T"
fi
```

**3. Build preflight** (Plan 01 T2). Manages `vendor/basalt` (clones it on first use — network;
refuses a dirty checkout, untracked files included; checks out `BASALT_SHA` detached), resolves
both base digests, runs `docker build --check` (lint; the context is not sent, nothing is built)
and prints the build command. Pass: exit 0 and the last line `preflight ok`. Missing docker or
network is **fail**, not skip.

```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | tail -1    # → preflight ok
```

**4. `./run-qwen3.8-flash-next`, `./run-inkling2-mini`, `./run-deepseek-v4.1-flash`, `./run-mistral5-nano`, `./run-muse-glimmer1.5-30b` and `./run-hy4.1-flash` dry runs** (Plan 01 T3; `./run-hy4-flash` from Plan 11 T1
to Plan 38 T1; `./run-inkling2-mini` from Plan 14 T1, 2026-11-21; `./run-deepseek-v4.1-flash` from Plan 30 T1, 2026-12-16; `./run-mistral5-nano` from Plan 32 T1,
2026-12-18; `./run-muse-glimmer1.5-30b` from Plan 33 T1, 2026-12-19; `./run-hy4.1-flash` from Plan 40 T1, 2026-12-28). The default packs of
`./run-qwen4-35b-a3b`, `./run-mistral5-nano`, `./run-muse-glimmer1.5-30b` and `./run-hy4.1-flash` must be readable and whole (`/mnt/noir` mounted): each launcher
reads its pack's header and architecture. **The owner removed the packs of `./run-qwen3.8-flash-next`, `./run-inkling2-mini` and
`./run-deepseek-v4.1-flash` and kept the launchers (Plan 38, 2026-12-23):** while such a pack is not on disk, steps 4, 5 and 5b
check its launcher on a stand-in of the same name that `scripts/stand-in-packs` writes, through `PACK`, and print
`stand-in: <launcher>`; a pack that comes back is used again. This is a check, not a skip: the engine parses the flags
of a stand-in as it does a real pack's. `./run-inkling2-mini` is also checked on two packs this step writes and removes — a whole
`inkling2` one, and one whose header claims more bytes than the file holds, which no real file can
stand in for (they hold only what a launcher reads: the magic, the section count, the file length,
one table entry and a `meta` section; the engine would not load them, and step 5b is where the real
pack meets the model's own parser). The real Inkling pack joined at Plan 14 T3, once it had been
downloaded. `DRY_RUN=1` runs every check the launcher makes and prints the
docker command; it starts nothing and creates nothing (a busy `:8700` is reported, not refused —
vLLM is the daily driver). The image is the newest one built for `BASALT_SHA`; before one exists
the step uses the stub `stub:none` and prints `image: stub:none` — say so in the tracker when it
did. Pass: no `FAIL` line, last line `dry-run ok`, and `storage/` was not created by it.
From Plan 25 T3 (2026-12-07) it also checks `LOAD_ORDER`/`LOAD_THREADS` in every launcher. Negative control (run it
when that block or the knobs change): the block with `LOAD_ORDER=plan` exported → `FAIL(dry:load) …: not file order
by default` for each launcher.

```bash
img=$(bash -c 'source lib/common.sh; load_pins; image_for_pin'); export IMAGE_OVERRIDE=${img:-stub:none}
sf=$(bash -c 'source lib/common.sh; slots_flag "$IMAGE_OVERRIDE"')   # --max-running, or --parallel up to v0.6.2 (Plan 21)
st=$(mktemp -d); declare -A sp=()          # stand-ins for the kept launchers whose default pack is not on disk (Plan 38)
while IFS=$'\t' read -r l p; do sp[$l]=$p; echo "stand-in: $l"; done < <(scripts/stand-in-packs "$st")
L() { PACK=${sp[${1#./}]:-${PACK:-}} "$@"; }   # L ./run-x …: run it, on its stand-in if it has one
d=$(DRY_RUN=1 L ./run-qwen3.8-flash-next 2>&1); s=$(DRY_RUN=1 L ./run-qwen3.8-flash-next --single 2>&1)
need() { local where=$1 out=$2 w; shift 2; for w; do [[ $out == *"$w"* ]] || echo "FAIL(dry:$where) missing: $w"; done; }
both=('-p 0.0.0.0:8700:8700' '--gpus device=0' '--ulimit memlock=-1' ':/models:ro' '-e BASALT_BUFFERED_IO=1' '--host 0.0.0.0'
      '--port 8700' '--alias cosmo-6000' '--allowed-host cosmo.lan' '--max-context 362144' '--kv int8'
      '--ple-io ram'
      '--vision dynamic' 'serve /models/Qwen3.8-FN-UD-Q6_K_XL.basalt' '(DRY_RUN) nothing started')
need default "$d" "${both[@]}" "$sf 3"
# the flag by literal, so slots_flag is checked and not only trusted: an unknown image is a new engine,
# and the v0.6.2 rollback image (when it is on disk) takes the old name
x=$(IMAGE_OVERRIDE=stub:none DRY_RUN=1 L ./run-qwen3.8-flash-next 2>&1); [[ $x == *' --max-running 3 '* ]] || echo 'FAIL(dry:slots) no --max-running for a new image'
old=iphands/basalt-blackwell:cu1343-sm120-9085245
if docker image inspect "$old" >/dev/null 2>&1; then
  x=$(IMAGE_OVERRIDE=$old DRY_RUN=1 L ./run-qwen3.8-flash-next 2>&1); [[ $x == *' --parallel '* ]] || echo 'FAIL(dry:slots) ./run-qwen3.8-flash-next: no --parallel for the v0.6.2 image'
fi
# Basalt 0.6.0 removed --slot-full-context and the per-slot split: no launcher may pass the flag, the
# knob's old 0 (the split) is refused by name, and its old 1 (what every slot now gets) still runs
[[ $d == *--slot-full-context* ]] && echo 'FAIL(dry:default) has --slot-full-context'
x=$(SLOT_FULL_CONTEXT=0 DRY_RUN=1 L ./run-qwen3.8-flash-next 2>&1) && echo 'FAIL(dry:slot-split) took SLOT_FULL_CONTEXT=0'
[[ $x == *SLOT_FULL_CONTEXT* ]] || echo 'FAIL(dry:slot-split) the refusal does not name the knob'
SLOT_FULL_CONTEXT=1 DRY_RUN=1 L ./run-qwen3.8-flash-next >/dev/null 2>&1 || echo 'FAIL(dry:slot-full) refused SLOT_FULL_CONTEXT=1'
need single "$s" "${both[@]}" "$sf 1"
[[ $s == *--slot-full-context* ]] && echo 'FAIL(dry:single) has --slot-full-context'
n=$(DRY_RUN=1 ./run-qwen3.8-flash-next /tmp/x.ninfer 2>&1) && echo 'FAIL(dry:ninfer) exit 0'
[[ $n == *../ninfer* ]] || echo 'FAIL(dry:ninfer) no ../ninfer pointer'
DRY_RUN=1 ./run-qwen3.8-flash-next /nonexistent/x.basalt >/dev/null 2>&1 && echo 'FAIL(dry:missing) exit 0'
DRY_RUN=1 ./run-qwen3.8-flash-next README.md >/dev/null 2>&1 && echo 'FAIL(dry:not-a-pack) exit 0'
k=$(API_KEY=k3y DRY_RUN=1 L ./run-qwen3.8-flash-next --single 2>&1); [[ $k == *k3y* ]] && echo 'FAIL(dry:api-key) printed'
fn=$(sed -n 's/^== pack:  \(.*\) ([0-9]* bytes, .*/\1/p' <<<"$d")      # ./run-qwen3.8-flash-next's default pack, a Flash-Next one
# ./run-inkling2-mini: Inkling 2 Mini's flags, none of the others', only an inkling2 pack, and only a whole one
ikd=$(mktemp -d)
mkpack() {   # mkpack <file> <architecture> <bytes the header claims beyond the file's real length> [experts.layout text]
  python3 -c '
import struct, sys
path, arch, extra = sys.argv[1], sys.argv[2], int(sys.argv[3])
layout = sys.argv[4].encode() if len(sys.argv) > 4 else b""
meta = ("{\"gguf_kv\": {\"general.architecture\": \"%s\"}}" % arch).encode()
n = 2 if layout else 1
off = 64 + 128 * n
head = struct.pack("<8sIIQ40s", b"BASALTMF", 2, n, off + len(layout) + len(meta) + extra, b"")
entry = struct.pack("<64sQQ32s16s", b"experts.layout", off, len(layout), b"", b"") if layout else b""
entry += struct.pack("<64sQQ32s16s", b"meta", off + len(layout), len(meta), b"", b"")
open(path, "wb").write(head + entry + layout + meta)' "$@"
}
# a Hy4-flash or Hy4.1-flash pack (one architecture): every other launcher refuses it and names ./run-hy4.1-flash (Plan 40)
mkpack "$ikd/Fake-Hy4.basalt" hy4flash 0; h4=$ikd/Fake-Hy4.basalt; h4no='./run-hy4.1-flash instead'
x=$(DRY_RUN=1 ./run-qwen3.8-flash-next "$h4" 2>&1) && echo 'FAIL(dry:run-arch) took a Hy4-flash pack'
[[ $x == *"$h4no"* ]] || echo 'FAIL(dry:run-arch) no ./run-hy4.1-flash pointer'
mkpack "$ikd/Fake-Inkling.basalt" inkling2 0; mkpack "$ikd/Cut-Short.basalt" inkling2 1048576
ik=$(DRY_RUN=1 ./run-inkling2-mini "$ikd/Fake-Inkling.basalt" 2>&1)
need ink "$ik" '-p 0.0.0.0:8700:8700' '--gpus device=0' '--ulimit memlock=-1' ':/models:ro' '-e BASALT_BUFFERED_IO=1' '--host 0.0.0.0' \
     '--port 8700' '--alias cosmo-6000' '--allowed-host cosmo.lan' '--max-context 362144' '--kv fp16' \
     "$sf 4" '--vision dynamic' 'serve /models/Fake-Inkling.basalt' '(DRY_RUN) nothing started'
[[ $ik == *'4 slots × up to 362144 (one KV pool)'* ]] || echo 'FAIL(dry:ink) the mode line does not say 4 slots'
[[ $ik == *--ple-io* ]] && echo 'FAIL(dry:ink) passes --ple-io'
x=$(PARALLEL=1 DRY_RUN=1 ./run-inkling2-mini "$ikd/Fake-Inkling.basalt" 2>&1)     # one request at a time, as before Plan 20
[[ $x == *"$sf 1 "* && $x == *'1 slot × 362144'* ]] || echo 'FAIL(dry:ink-parallel) PARALLEL=1 is not one slot'
PARALLEL=9 DRY_RUN=1 ./run-inkling2-mini "$ikd/Fake-Inkling.basalt" >/dev/null 2>&1 && echo 'FAIL(dry:ink-parallel) took PARALLEL=9'
[[ $ik == *--slot-full-context* ]] && echo 'FAIL(dry:ink) has --slot-full-context'
c=$(DRY_RUN=1 ./run-inkling2-mini "$ikd/Cut-Short.basalt" 2>&1) && echo 'FAIL(dry:ink-cut) took a pack shorter than its header says'
[[ $c == *incomplete* ]] || echo 'FAIL(dry:ink-cut) does not say incomplete'
x=$(DRY_RUN=1 ./run-inkling2-mini "$fn" 2>&1) && echo 'FAIL(dry:ink-arch) took a Flash-Next pack'
[[ $x == *'./run-qwen3.8-flash-next instead'* ]] || echo 'FAIL(dry:ink-arch) no ./run-qwen3.8-flash-next pointer'
x=$(DRY_RUN=1 ./run-inkling2-mini "$h4" 2>&1) && echo 'FAIL(dry:ink-arch) took a Hy4-flash pack'
[[ $x == *"$h4no"* ]] || echo 'FAIL(dry:ink-arch) no ./run-hy4.1-flash pointer'
KV=int8 DRY_RUN=1 ./run-inkling2-mini "$ikd/Fake-Inkling.basalt" >/dev/null 2>&1 && echo 'FAIL(dry:ink-kv) took KV=int8'
# a pack whose experts the pinned engine cannot decode (Plan 18; Basalt 0.6.0 on takes ggml types 40 and
# 46): with no IMAGE_OVERRIDE a dry run reports it (a real run refuses); with one — this step exports
# it — a note and the run goes on; a pack of native formats, or one with no layout section, says nothing
mkpack "$ikd/Old-Form.basalt" inkling2 0 $'# experts v6\n0 40 40 0 16\n1 8 8 16 16\n'
mkpack "$ikd/Native.basalt" inkling2 0 $'# experts v6\n0 40 40 0 16\n1 46 46 16 16\n'
x=$(DRY_RUN=1 ./run-inkling2-mini "$ikd/Old-Form.basalt" 2>&1) || echo 'FAIL(dry:ink-form) refused under IMAGE_OVERRIDE'
[[ $x == *'== note:'*'format 8'*'cannot decode'* ]] || echo 'FAIL(dry:ink-form) no note under IMAGE_OVERRIDE'
x=$(IMAGE_OVERRIDE='' DRY_RUN=1 ./run-inkling2-mini "$ikd/Old-Form.basalt" 2>&1)
[[ $x == *'a real run would refuse'*'format 8'*'cannot decode'* ]] || echo 'FAIL(dry:ink-form) the dry run does not report the format'
x=$(IMAGE_OVERRIDE='' DRY_RUN=1 ./run-inkling2-mini "$ikd/Native.basalt" 2>&1); [[ $x == *'cannot decode'* ]] && echo 'FAIL(dry:ink-form) fired on NVFP4 and MXFP8'
[[ $ik == *'cannot decode'* ]] && echo 'FAIL(dry:ink-form) fired on a pack with no layout section'
MAX_CONTEXT=1048577 DRY_RUN=1 ./run-inkling2-mini "$ikd/Fake-Inkling.basalt" >/dev/null 2>&1 && echo 'FAIL(dry:ink-ctx) took MAX_CONTEXT=1048577'
k=$(API_KEY=k3y DRY_RUN=1 ./run-inkling2-mini "$ikd/Fake-Inkling.basalt" 2>&1); [[ $k == *k3y* ]] && echo 'FAIL(dry:ink-api-key) printed'
o=$(BUFFERED_IO=0 DRY_RUN=1 ./run-inkling2-mini "$ikd/Fake-Inkling.basalt" 2>&1)
[[ $o == *'-e BASALT_BUFFERED_IO=0'* && $o == *'io=direct'* ]] || echo 'FAIL(dry:buffered-io) ./run-inkling2-mini ignores BUFFERED_IO=0'
ir=$(DRY_RUN=1 L ./run-inkling2-mini 2>&1)          # its default: the real pack
need ink-default "$ir" '--max-context 362144' '--kv fp16' "$sf 4" '--vision dynamic' \
     'serve /models/Inkling-2-Mini-NVFP4-MX8.basalt' '(DRY_RUN) nothing started'
[[ $ir == *'cannot decode'* ]] && echo 'FAIL(dry:ink-default) the default pack is one the pinned engine cannot decode'   # note or report
ink=$(sed -n 's/^== pack:  \(.*\) ([0-9]* bytes, .*/\1/p' <<<"$ir")
for l in './run-qwen3.8-flash-next'; do        # and it sends an Inkling pack to ./run-inkling2-mini
  for p in "$ikd/Fake-Inkling.basalt" "${ink:-/nonexistent/no-default-inkling-pack}"; do
    x=$(DRY_RUN=1 "$l" "$p" 2>&1) && echo "FAIL(dry:ink-pointer) $l took an Inkling pack"
    [[ $x == *'./run-inkling2-mini instead'* ]] || echo "FAIL(dry:ink-pointer) $l does not name ./run-inkling2-mini for $p"
  done
done
# ./run-deepseek-v4.1-flash (Plan 30): DeepSeek-V4.1-Flash's flags, none of the others', only a deepseek41 pack, and only a whole one
mkpack "$ikd/Fake-DeepSeek.basalt" deepseek41 0; mkpack "$ikd/Cut-DeepSeek.basalt" deepseek41 1048576
ds=$(DRY_RUN=1 ./run-deepseek-v4.1-flash "$ikd/Fake-DeepSeek.basalt" 2>&1)
need deepseek "$ds" '-p 0.0.0.0:8700:8700' '--gpus device=0' '--ulimit memlock=-1' ':/models:ro' '-e BASALT_BUFFERED_IO=1' '--host 0.0.0.0' \
     '--port 8700' '--alias cosmo-6000' '--allowed-host cosmo.lan' '--max-context 400000' '--kv fp8 --ple-io direct' \
     "$sf 4" '--vision dynamic' 'serve /models/Fake-DeepSeek.basalt' '(DRY_RUN) nothing started'
[[ $ds == *'4 slots × up to 400000 (one KV pool)'* ]] || echo 'FAIL(dry:deepseek) the mode line does not say 4 slots'
x=$(PARALLEL=1 DRY_RUN=1 ./run-deepseek-v4.1-flash "$ikd/Fake-DeepSeek.basalt" 2>&1)
[[ $x == *"$sf 1 "* && $x == *'1 slot × 400000'* ]] || echo 'FAIL(dry:deepseek-parallel) PARALLEL=1 is not one slot'
PARALLEL=65 DRY_RUN=1 ./run-deepseek-v4.1-flash "$ikd/Fake-DeepSeek.basalt" >/dev/null 2>&1 && echo 'FAIL(dry:deepseek-parallel) took PARALLEL=65'
x=$(PLE_IO=ram DRY_RUN=1 ./run-deepseek-v4.1-flash "$ikd/Fake-DeepSeek.basalt" 2>&1)
[[ $x == *'--ple-io ram '* && $x == *'ple-io=ram'* ]] || echo 'FAIL(dry:deepseek-ple) PLE_IO=ram is not passed'
PLE_IO=disk DRY_RUN=1 ./run-deepseek-v4.1-flash "$ikd/Fake-DeepSeek.basalt" >/dev/null 2>&1 && echo 'FAIL(dry:deepseek-ple) took PLE_IO=disk'
KV=int8 DRY_RUN=1 ./run-deepseek-v4.1-flash "$ikd/Fake-DeepSeek.basalt" >/dev/null 2>&1 && echo 'FAIL(dry:deepseek-kv) took KV=int8'
MAX_CONTEXT=1048577 DRY_RUN=1 ./run-deepseek-v4.1-flash "$ikd/Fake-DeepSeek.basalt" >/dev/null 2>&1 && echo 'FAIL(dry:deepseek-ctx) took MAX_CONTEXT=1048577'
c=$(DRY_RUN=1 ./run-deepseek-v4.1-flash "$ikd/Cut-DeepSeek.basalt" 2>&1) && echo 'FAIL(dry:deepseek-cut) took a pack shorter than its header says'
[[ $c == *incomplete* ]] || echo 'FAIL(dry:deepseek-cut) does not say incomplete'
for pair in "$fn|./run-qwen3.8-flash-next instead" "$h4|$h4no" "$ikd/Fake-Inkling.basalt|./run-inkling2-mini instead"; do
  x=$(DRY_RUN=1 ./run-deepseek-v4.1-flash "${pair%%|*}" 2>&1) && echo "FAIL(dry:deepseek-arch) took ${pair%%|*}"
  [[ $x == *"${pair#*|}"* ]] || echo "FAIL(dry:deepseek-arch) no '${pair#*|}' pointer for ${pair%%|*}"
done
k=$(API_KEY=k3y DRY_RUN=1 ./run-deepseek-v4.1-flash "$ikd/Fake-DeepSeek.basalt" 2>&1); [[ $k == *k3y* ]] && echo 'FAIL(dry:deepseek-api-key) printed'
dr=$(DRY_RUN=1 L ./run-deepseek-v4.1-flash 2>&1)     # its default: the real pack, on NFS, or its stand-in
need deepseek-default "$dr" '--max-context 400000' '--kv fp8 --ple-io direct' "$sf 4" '--vision dynamic' \
     'serve /models/DeepSeek-V4.1-Flash-1214-UD-IQ1_M.basalt' '(DRY_RUN) nothing started'
[[ -n ${sp[run-deepseek-v4.1-flash]:-} ]] || need deepseek-default "$dr" 'ple-io=direct and the pack is on nfs'     # a stand-in is not on NFS
dsp=$(sed -n 's/^== pack:  \(.*\) ([0-9]* bytes, .*/\1/p' <<<"$dr")
for l in './run-qwen3.8-flash-next' './run-inkling2-mini'; do     # and the other two send a DeepSeek pack to ./run-deepseek-v4.1-flash (Plan 30 T2)
  for p in "$ikd/Fake-DeepSeek.basalt" "${dsp:-/nonexistent/no-default-deepseek-pack}"; do
    x=$(DRY_RUN=1 "$l" "$p" 2>&1) && echo "FAIL(dry:deepseek-pointer) $l took a DeepSeek pack"
    [[ $x == *'./run-deepseek-v4.1-flash instead'* ]] || echo "FAIL(dry:deepseek-pointer) $l does not name ./run-deepseek-v4.1-flash for $p"
  done
done
# ./run-mistral5-nano (Plan 32): Mistral 5 Nano's flags, Mistral's sampling, none of the others', only a mistral5 pack, and only a whole one
mkpack "$ikd/Fake-M5.basalt" mistral5 0; mkpack "$ikd/Cut-M5.basalt" mistral5 1048576
m5=$(DRY_RUN=1 ./run-mistral5-nano "$ikd/Fake-M5.basalt" 2>&1)
need m5 "$m5" '-p 0.0.0.0:8700:8700' '--gpus device=0' '--ulimit memlock=-1' ':/models:ro' '-e BASALT_BUFFERED_IO=1' '--host 0.0.0.0' \
     '--port 8700' '--alias cosmo-6000' '--allowed-host cosmo.lan' '--max-context 1048576' '--kv fp8' "$sf 6" '--vision dynamic' \
     '--reasoning-effort max' '--temperature 1.0 --top-p 1.0 --top-k 0 --min-p 0.005 --presence-penalty 0 --repetition-penalty 1.0' \
     'serve /models/Fake-M5.basalt' '(DRY_RUN) nothing started'
[[ $m5 == *'6 slots × up to 1048576 (one KV pool)'* ]] || echo 'FAIL(dry:m5) the mode line does not say 6 slots'
[[ $m5 == *--ple-io* ]] && echo 'FAIL(dry:m5) passes --ple-io'
x=$(DRY_RUN=1 ./run-mistral5-nano --single "$ikd/Fake-M5.basalt" 2>&1)
[[ $x == *"$sf 1 "* && $x == *'1 slot × 1048576'* ]] || echo 'FAIL(dry:m5-single) --single is not one slot'
x=$(PARALLEL=2 EFFORT=high KV=int8 DRY_RUN=1 ./run-mistral5-nano "$ikd/Fake-M5.basalt" 2>&1)
[[ $x == *"$sf 2 "* && $x == *'--reasoning-effort high '* && $x == *'--kv int8 '* ]] || echo 'FAIL(dry:m5-knobs) PARALLEL, EFFORT or KV from the caller does not win'
for v in PARALLEL=65 KV=fp16 EFFORT=xhigh VISION=cpu MAX_CONTEXT=1048577; do
  env "$v" DRY_RUN=1 ./run-mistral5-nano "$ikd/Fake-M5.basalt" >/dev/null 2>&1 && echo "FAIL(dry:m5-knobs) took $v"
done
c=$(DRY_RUN=1 ./run-mistral5-nano "$ikd/Cut-M5.basalt" 2>&1) && echo 'FAIL(dry:m5-cut) took a pack shorter than its header says'
[[ $c == *incomplete* ]] || echo 'FAIL(dry:m5-cut) does not say incomplete'
for pair in "$fn|./run-qwen3.8-flash-next instead" "$h4|$h4no" "$ikd/Fake-Inkling.basalt|./run-inkling2-mini instead" "$ikd/Fake-DeepSeek.basalt|./run-deepseek-v4.1-flash instead"; do
  x=$(DRY_RUN=1 ./run-mistral5-nano "${pair%%|*}" 2>&1) && echo "FAIL(dry:m5-arch) took ${pair%%|*}"
  [[ $x == *"${pair#*|}"* ]] || echo "FAIL(dry:m5-arch) no '${pair#*|}' pointer for ${pair%%|*}"
done
k=$(API_KEY=k3y DRY_RUN=1 ./run-mistral5-nano "$ikd/Fake-M5.basalt" 2>&1); [[ $k == *k3y* ]] && echo 'FAIL(dry:m5-api-key) printed'
mr=$(DRY_RUN=1 ./run-mistral5-nano 2>&1)           # its default: the real pack
need m5-default "$mr" '--max-context 1048576' '--kv fp8' "$sf 6" '--vision dynamic' '--reasoning-effort max' \
     'serve /models/Mistral-5-Nano-Preview-MXFP4.basalt' '(DRY_RUN) nothing started'
m5p=$(sed -n 's/^== pack:  \(.*\) ([0-9]* bytes, .*/\1/p' <<<"$mr")
for l in './run-qwen3.8-flash-next' './run-inkling2-mini' './run-deepseek-v4.1-flash'; do     # and the other three send a Mistral 5 pack to ./run-mistral5-nano (Plan 32 T2)
  for p in "$ikd/Fake-M5.basalt" "${m5p:-/nonexistent/no-default-m5-pack}"; do
    x=$(DRY_RUN=1 "$l" "$p" 2>&1) && echo "FAIL(dry:m5-pointer) $l took a Mistral 5 pack"
    [[ $x == *'./run-mistral5-nano instead'* ]] || echo "FAIL(dry:m5-pointer) $l does not name ./run-mistral5-nano for $p"
  done
done
# ./run-muse-glimmer1.5-30b (Plan 33): Muse Glimmer 1.5's flags, the pack's sampling, none of the others', only a museglimmer pack, and only a whole one
mkpack "$ikd/Fake-Muse.basalt" museglimmer 0; mkpack "$ikd/Cut-Muse.basalt" museglimmer 1048576
mu=$(DRY_RUN=1 ./run-muse-glimmer1.5-30b "$ikd/Fake-Muse.basalt" 2>&1)
need muse "$mu" '-p 0.0.0.0:8700:8700' '--gpus device=0' '--ulimit memlock=-1' ':/models:ro' '-e BASALT_BUFFERED_IO=1' '--host 0.0.0.0' \
     '--port 8700' '--alias cosmo-6000' '--allowed-host cosmo.lan' '--max-context 1048576' '--kv int8' "$sf 6" '--vision dynamic' \
     '--reasoning-effort xhigh' '--temperature 1.0 --top-p 0.95 --top-k 64 --min-p 0 --presence-penalty 0 --repetition-penalty 1.0' \
     'serve /models/Fake-Muse.basalt' '(DRY_RUN) nothing started'
[[ $mu == *'6 slots × up to 1048576 (one KV pool)'* ]] || echo 'FAIL(dry:muse) the mode line does not say 6 slots'
[[ $mu == *--ple-io* ]] && echo 'FAIL(dry:muse) passes --ple-io'
x=$(DRY_RUN=1 ./run-muse-glimmer1.5-30b --single "$ikd/Fake-Muse.basalt" 2>&1)
[[ $x == *"$sf 1 "* && $x == *'1 slot × 1048576'* ]] || echo 'FAIL(dry:muse-single) --single is not one slot'
x=$(PARALLEL=2 EFFORT=high KV=nvfp4 DRY_RUN=1 ./run-muse-glimmer1.5-30b "$ikd/Fake-Muse.basalt" 2>&1)
[[ $x == *"$sf 2 "* && $x == *'--reasoning-effort high '* && $x == *'--kv nvfp4 '* ]] || echo 'FAIL(dry:muse-knobs) PARALLEL, EFFORT or KV from the caller does not win'
for v in PARALLEL=65 KV=k8v4 EFFORT=max VISION=cpu MAX_CONTEXT=1048577; do
  env "$v" DRY_RUN=1 ./run-muse-glimmer1.5-30b "$ikd/Fake-Muse.basalt" >/dev/null 2>&1 && echo "FAIL(dry:muse-knobs) took $v"
done
c=$(DRY_RUN=1 ./run-muse-glimmer1.5-30b "$ikd/Cut-Muse.basalt" 2>&1) && echo 'FAIL(dry:muse-cut) took a pack shorter than its header says'
[[ $c == *incomplete* ]] || echo 'FAIL(dry:muse-cut) does not say incomplete'
for pair in "$fn|./run-qwen3.8-flash-next instead" "$h4|$h4no" "$ikd/Fake-Inkling.basalt|./run-inkling2-mini instead" "$ikd/Fake-DeepSeek.basalt|./run-deepseek-v4.1-flash instead" "$ikd/Fake-M5.basalt|./run-mistral5-nano instead"; do
  x=$(DRY_RUN=1 ./run-muse-glimmer1.5-30b "${pair%%|*}" 2>&1) && echo "FAIL(dry:muse-arch) took ${pair%%|*}"
  [[ $x == *"${pair#*|}"* ]] || echo "FAIL(dry:muse-arch) no '${pair#*|}' pointer for ${pair%%|*}"
done
k=$(API_KEY=k3y DRY_RUN=1 ./run-muse-glimmer1.5-30b "$ikd/Fake-Muse.basalt" 2>&1); [[ $k == *k3y* ]] && echo 'FAIL(dry:muse-api-key) printed'
mur=$(DRY_RUN=1 ./run-muse-glimmer1.5-30b 2>&1)        # its default: the real pack
need muse-default "$mur" '--max-context 1048576' '--kv int8' "$sf 6" '--vision dynamic' '--reasoning-effort xhigh' \
     'serve /models/Muse-Glimmer-1.5-30B-NVFP4.basalt' '(DRY_RUN) nothing started'
mup=$(sed -n 's/^== pack:  \(.*\) ([0-9]* bytes, .*/\1/p' <<<"$mur")
for l in './run-qwen3.8-flash-next' './run-inkling2-mini' './run-deepseek-v4.1-flash' './run-mistral5-nano'; do     # and the other four send a Muse pack to ./run-muse-glimmer1.5-30b (Plan 33 T2)
  for p in "$ikd/Fake-Muse.basalt" "${mup:-/nonexistent/no-default-muse-pack}"; do
    x=$(DRY_RUN=1 "$l" "$p" 2>&1) && echo "FAIL(dry:muse-pointer) $l took a Muse Glimmer pack"
    [[ $x == *'./run-muse-glimmer1.5-30b instead'* ]] || echo "FAIL(dry:muse-pointer) $l does not name ./run-muse-glimmer1.5-30b for $p"
  done
done
# ./run-hy4.1-flash (Plan 40): Hy4.1-flash's flags, Tencent's sampling, the Engram table in RAM, only an hy4flash pack, and only a whole one
mkpack "$ikd/Cut-Hy4.basalt" hy4flash 1048576
hy=$(DRY_RUN=1 ./run-hy4.1-flash "$h4" 2>&1)
need hy41 "$hy" '-p 0.0.0.0:8700:8700' '--gpus device=0' '--ulimit memlock=-1' ':/models:ro' '-e BASALT_BUFFERED_IO=1' '--host 0.0.0.0' \
     '--port 8700' '--alias cosmo-6000' '--allowed-host cosmo.lan' '--max-context 400000' '--kv fp8 --ple-io ram --vram-reserve-mib 2560' "$sf 4" '--vision dynamic' \
     '--reasoning-effort high' '--temperature 0.9 --top-p 1.0 --top-k 0 --min-p 0 --presence-penalty 0 --repetition-penalty 1.0' \
     'serve /models/Fake-Hy4.basalt' '(DRY_RUN) nothing started'
[[ $hy == *'4 slots × up to 400000 (one KV pool)'* ]] || echo 'FAIL(dry:hy41) the mode line does not say 4 slots'
x=$(DRY_RUN=1 ./run-hy4.1-flash --single "$h4" 2>&1)
[[ $x == *"$sf 1 "* && $x == *'1 slot × 400000'* ]] || echo 'FAIL(dry:hy41-single) --single is not one slot'
x=$(PARALLEL=2 EFFORT=none KV=int8 PLE_IO=direct VRAM_RESERVE_MIB=512 DRY_RUN=1 ./run-hy4.1-flash "$h4" 2>&1)
[[ $x == *"$sf 2 "* && $x == *'--reasoning-effort none '* && $x == *'--kv int8 --ple-io direct --vram-reserve-mib 512 '* ]] || echo 'FAIL(dry:hy41-knobs) PARALLEL, EFFORT, KV, PLE_IO or VRAM_RESERVE_MIB from the caller does not win'
for v in PARALLEL=65 KV=k8v4 PLE_IO=disk VRAM_RESERVE_MIB=2g EFFORT=max VISION=cpu MAX_CONTEXT=1048577; do
  env "$v" DRY_RUN=1 ./run-hy4.1-flash "$h4" >/dev/null 2>&1 && echo "FAIL(dry:hy41-knobs) took $v"
done
c=$(DRY_RUN=1 ./run-hy4.1-flash "$ikd/Cut-Hy4.basalt" 2>&1) && echo 'FAIL(dry:hy41-cut) took a pack shorter than its header says'
[[ $c == *incomplete* ]] || echo 'FAIL(dry:hy41-cut) does not say incomplete'
for pair in "$fn|./run-qwen3.8-flash-next instead" "$ikd/Fake-Inkling.basalt|./run-inkling2-mini instead" "$ikd/Fake-DeepSeek.basalt|./run-deepseek-v4.1-flash instead" "$ikd/Fake-M5.basalt|./run-mistral5-nano instead" "$ikd/Fake-Muse.basalt|./run-muse-glimmer1.5-30b instead"; do
  x=$(DRY_RUN=1 ./run-hy4.1-flash "${pair%%|*}" 2>&1) && echo "FAIL(dry:hy41-arch) took ${pair%%|*}"
  [[ $x == *"${pair#*|}"* ]] || echo "FAIL(dry:hy41-arch) no '${pair#*|}' pointer for ${pair%%|*}"
done
k=$(API_KEY=k3y DRY_RUN=1 ./run-hy4.1-flash "$h4" 2>&1); [[ $k == *k3y* ]] && echo 'FAIL(dry:hy41-api-key) printed'
hyr=$(DRY_RUN=1 ./run-hy4.1-flash 2>&1)            # its default: the real pack
need hy41-default "$hyr" '--max-context 400000' '--kv fp8 --ple-io ram --vram-reserve-mib 2560' "$sf 4" '--vision dynamic' '--reasoning-effort high' \
     'serve /models/Hy4.1-flash-NVFP4.basalt' '(DRY_RUN) nothing started'
[[ $hyr == *'== note:  ple-io=direct'* ]] && echo 'FAIL(dry:hy41-default) the NFS note with the table in RAM'
rm -rf "$ikd"
# ./run-two (Plan 35): Muse on :8700 then Qwen4 on :8710 through the launchers' own knobs, 400000 each, KV held from
# start on both; one server's knobs never reach the other
tw=$(DRY_RUN=1 ./run-two 2>&1)
need two "$tw" '[muse] docker run --rm --name basalt ' '-p 0.0.0.0:8700:8700' '--port 8700 --alias cosmo-6000 ' \
     '[qwen4] docker run --rm --name basalt-qwen4 ' '-p 0.0.0.0:8710:8710' '--port 8710 --alias cosmo-6000-qwen4 ' \
     'serve /models/Muse-Glimmer-1.5-30B-NVFP4.basalt' 'serve /models/Qwen4-35B-A3B-NVFP4.basalt' '(DRY_RUN) nothing started'
[[ $(grep -c -- '--max-context 400000 .*--kv-pool full $' <<<"$tw") == 2 ]] || echo 'FAIL(dry:two) not both at --max-context 400000 with --kv-pool full last'
x=$(PORT=9999 NAME=other ALIAS=other KV=fp16 EXTRA_ARGS=--bogus PACK=/nonexistent DRY_RUN=1 ./run-two 2>&1) || echo 'FAIL(dry:two-leak) a caller knob broke it'
[[ $x == *9999* || $x == *--bogus* || $x == *'--kv fp16'* || $x == *'--name other'* ]] && echo 'FAIL(dry:two-leak) a single launcher knob reached a server'
x=$(KV_POOL=300k MAX_CONTEXT=200000 DRY_RUN=1 ./run-two 2>&1)
[[ $(grep -c -- '--max-context 200000 .*--kv-pool 300k $' <<<"$x") == 2 ]] || echo 'FAIL(dry:two-knobs) KV_POOL or MAX_CONTEXT does not reach both'
for v in KV_POOL=x MUSE_PORT=8710 QWEN4_NAME=basalt READY_TIMEOUT=0; do
  env "$v" DRY_RUN=1 ./run-two >/dev/null 2>&1 && echo "FAIL(dry:two-knobs) took $v"
done
# ./run-qwen4-35b-a3b: ./run-qwen3.8-flash-next with Qwen4's pack, context and sampling defaults (Plan 21) and, from 2026-12-04, the owner's
# six slots and effort xhigh, and from Plan 27 (2026-12-07) the MTP drafter; the caller's EXTRA_ARGS come last, and
# PARALLEL, EFFORT, DRAFTER and --single still decide
q4=$(EXTRA_ARGS='--top-k 7' DRY_RUN=1 ./run-qwen4-35b-a3b 2>&1)
need qwen4 "$q4" '--max-context 400000' '--kv int8' '--ple-io ram' "$sf 6" 'serve /models/Qwen4-35B-A3B-NVFP4.basalt' \
     '--reasoning-effort xhigh' '--reasoning-budget-tokens 262144 --drafter mtp' '--temperature 1.0' '--top-p 0.95' '--top-k 20 ' \
     '--presence-penalty 0' '--repetition-penalty 1.0 --top-k 7' '(DRY_RUN) nothing started'
x=$(PARALLEL=3 EFFORT=high DRY_RUN=1 ./run-qwen4-35b-a3b 2>&1)
[[ $x == *"$sf 3 "* && $x == *'--reasoning-effort high '* ]] || echo 'FAIL(dry:qwen4-knobs) PARALLEL or EFFORT from the caller does not win'
x=$(DRAFTER=dflash2 DRY_RUN=1 ./run-qwen4-35b-a3b 2>&1); [[ $x == *'--drafter dflash2 '* && $x != *'--drafter mtp'* ]] || echo 'FAIL(dry:qwen4-drafter) DRAFTER=dflash2 is not passed'
x=$(DRAFTER=x DRY_RUN=1 ./run-qwen4-35b-a3b 2>&1) && echo 'FAIL(dry:qwen4-drafter) took DRAFTER=x'
[[ $x == *DRAFTER* ]] || echo 'FAIL(dry:qwen4-drafter) the refusal does not name the knob'
x=$(DRY_RUN=1 ./run-qwen4-35b-a3b --single 2>&1) || echo 'FAIL(dry:qwen4-single) refused --single'
[[ $x == *"$sf 1 "* ]] || echo 'FAIL(dry:qwen4-single) --single is not one slot'
# ./preload: the dd it would run takes its range from the pack's own table, and reads nothing dry
# (no default pack since Plan 38: on DeepSeek's, whose table ./preload is for)
pl=$(DRY_RUN=1 ./preload "$dsp" 2>&1)
row=$(./preload --list "$dsp" 2>/dev/null | awk '$1 == "engram" { print "skip=" $2 " count=" $3 }')
need preload "$pl" 'iflag=skip_bytes,count_bytes' "${row:-NO-ENGRAM-ROW}" '(DRY_RUN) nothing read'
# BUFFERED_IO=0 is upstream's direct reads, in the launchers and in the preload that must match them
for l in './run-qwen3.8-flash-next' './run-qwen3.8-flash-next --single'; do
  read -r -a cmd <<<"$l"; o=$(BUFFERED_IO=0 DRY_RUN=1 L "${cmd[@]}" 2>&1)
  [[ $o == *'-e BASALT_BUFFERED_IO=0'* && $o == *'io=direct'* ]] || echo "FAIL(dry:buffered-io) $l ignores BUFFERED_IO=0"
done
need preload-direct "$(BUFFERED_IO=0 DRY_RUN=1 ./preload "$dsp" 2>&1)" 'iflag=direct,skip_bytes,count_bytes'
# LOAD_ORDER and LOAD_THREADS (Plan 25, patches/0003): every launcher reads in file order by default with the
# engine's own readers; plan is upstream's order; both reach the engine; a bad value is refused
for l in './run-qwen3.8-flash-next' './run-qwen3.8-flash-next --single' './run-inkling2-mini' './run-qwen4-35b-a3b' './run-deepseek-v4.1-flash' './run-mistral5-nano' './run-muse-glimmer1.5-30b' './run-hy4.1-flash'; do
  read -r -a cmd <<<"$l"; o=$(DRY_RUN=1 L "${cmd[@]}" 2>&1)
  [[ $o == *'-e BASALT_LOAD_ORDER=file '* && $o != *BASALT_LOAD_THREADS* && $o == *', load=file'* ]] || echo "FAIL(dry:load) $l: not file order by default"
  o=$(LOAD_ORDER=plan LOAD_THREADS=4 DRY_RUN=1 L "${cmd[@]}" 2>&1)
  [[ $o == *'-e BASALT_LOAD_ORDER=plan '* && $o == *'-e BASALT_LOAD_THREADS=4 '* && $o == *', load=plan×4'* ]] || echo "FAIL(dry:load) $l: LOAD_ORDER=plan LOAD_THREADS=4 not passed"
done
for v in LOAD_ORDER=x LOAD_THREADS=0 LOAD_THREADS=65; do PACK=$fn env "$v" DRY_RUN=1 ./run-qwen3.8-flash-next >/dev/null 2>&1 && echo "FAIL(dry:load) ./run-qwen3.8-flash-next took $v"; done
DRY_RUN=1 ./preload "$dsp" no-such-section >/dev/null 2>&1 && echo 'FAIL(dry:preload) took an unknown section'
./preload --list >/dev/null 2>&1 && echo 'FAIL(dry:preload) ran with no pack named'
rm -rf "$st"
echo "dry-run ok (image: $IMAGE_OVERRIDE)"; unset IMAGE_OVERRIDE
```

**5. Flags vs the built image** (Plan 01 T5). Every `--flag` the dry runs (`./run-qwen3.8-flash-next`, `./run-qwen3.8-flash-next --single`,
`./run-inkling2-mini`, `./run-qwen4-35b-a3b`, `./run-deepseek-v4.1-flash`, `./run-mistral5-nano`, `./run-muse-glimmer1.5-30b`, `./run-hy4.1-flash`) pass to `serve` must
be one the built image accepts, decided by the image's own server code — the check Basalt makes at
startup: a server option from `serve.config.build_parser()`, or an engine flag found in
`bin/basalt` by `serve.config.engine_flags_of` (the server stops at start on any other name). No
GPU, `--network none`. Pass: one line `flags ok (…)`. No image for `BASALT_SHA` is **fail**.
Negative control (run it when this step changes): `EXTRA_ARGS=--no-such-flag` → `FAIL(flags)`.

```bash
img=$(bash -c 'source lib/common.sh; load_pins; image_for_pin')
if [[ -z $img ]]; then echo 'FAIL(flags) no image for BASALT_SHA — run ./build'; else
st=$(mktemp -d); declare -A sp=()          # stand-ins for the kept launchers whose default pack is not on disk (Plan 38)
while IFS=$'\t' read -r l p; do sp[$l]=$p; echo "stand-in: $l"; done < <(scripts/stand-in-packs "$st")
L() { PACK=${sp[${1#./}]:-${PACK:-}} "$@"; }   # L ./run-x …: run it, on its stand-in if it has one
mapfile -t flags < <({ DRY_RUN=1 L ./run-qwen3.8-flash-next; DRY_RUN=1 L ./run-qwen3.8-flash-next --single; DRY_RUN=1 L ./run-inkling2-mini; DRY_RUN=1 ./run-qwen4-35b-a3b; DRY_RUN=1 L ./run-deepseek-v4.1-flash; DRY_RUN=1 ./run-mistral5-nano; DRY_RUN=1 ./run-muse-glimmer1.5-30b; DRY_RUN=1 ./run-hy4.1-flash; DRY_RUN=1 ./run-two; } 2>/dev/null \
  | grep -o ' serve /models/.*' | tr ' ' '\n' | grep -E '^--[a-z]' | sort -u)
rm -rf "$st"
docker run --rm --network none -w /opt/basalt --entrypoint /opt/basalt/.venv/bin/python "$img" -c '
import sys
from serve.config import build_parser, server_options, engine_flags_of
srv = set(server_options(build_parser())); eng = engine_flags_of("/opt/basalt/bin/basalt") or set()
fl = sys.argv[1:]; bad = [f for f in fl if f[2:] not in srv and f not in eng]
ns = sum(f[2:] in srv for f in fl)
print("\n".join("FAIL(flags) " + f for f in bad) if bad or not fl else
      f"flags ok ({len(fl) - ns} engine, {ns} server: {len(eng)} engine flags known)")
if not fl: print("FAIL(flags) ./run-qwen3.8-flash-next emitted no flags")' "${flags[@]}"
fi
```

**5b. Flags vs the pack's own model** (Plan 11 T1, 2026-11-20). Step 5 matches a name against every
flag in the binary, whichever model owns it, so it passed `--ple-io` for a Hy4-flash pack that the
server then refused at start (2026-11-20; engine flags are per model — Plan 11 § *Pre-Identified
Bug/Issue*). This step runs the check the server itself makes before it loads anything: each dry
run's words go through `serve.config.parse_settings` and `serve.engine.vision.model_plan`
(`basalt --model <pack> <engine words> --gpu-plan`), which parses them by the rules of the model **in
that pack** and loads nothing. `--network none`; the pack's directory is mounted read-only; no
`--gpus` flag is passed, and `NVIDIA_VISIBLE_DEVICES=void` hides the cards (from Plan 29 T1, 2026-12-15: docker's
default runtime on this host is `nvidia` and the image says `all`, so until then the container saw both cards). From
v0.8.0 `--gpu-plan` also plans the start's memory on the card and ends with `gpu 0: CUDA sees 0 of the 1 GPUs chosen`
where there is none. The engine parses the flags, values included, before it looks for a card, so that one message,
word for word, is a pass; any other is a `FAIL`. Pass: one `pack flags ok (…)` line per launcher mode — ten since Plan 40 T1 (`./run-hy4.1-flash`): `./run-inkling2-mini`
from Plan 14 T3, `./run-qwen4-35b-a3b` from Plan 21 T5, `./run-deepseek-v4.1-flash` from Plan 30 T1, `./run-mistral5-nano` from Plan 32 T1, `./run-muse-glimmer1.5-30b` from
Plan 33 T1, `./run-two|muse` and `./run-two|qwen4` (each half of `./run-two`'s dry run) from Plan 35 T1 — and no `FAIL`.
No image for `BASALT_SHA` is **fail**. Negative controls (run them when this step or a launcher's
flags change): `EXTRA_ARGS='--ple-io ram'` → `FAIL(pack-flags) ./run-inkling2-mini: unknown argument: --ple-io`
and the same for `./run-mistral5-nano` and `./run-muse-glimmer1.5-30b`, while the other lines stay ok; `EXTRA_ARGS='--kv int8'` →
`FAIL(pack-flags) ./run-deepseek-v4.1-flash: --kv int8: invalid value; accepted: fp8 (default), fp16`; a removed flag,
`EXTRA_ARGS=--slot-full-context` → `FAIL(pack-flags) …: unknown argument: --slot-full-context` for all
but `./run-two`, which takes no caller `EXTRA_ARGS` (step 5 passes it: two messages in the v0.6.0 binary still spell it).
The first two were seen on stand-ins and the first on real packs too (Plan 38 T1, 2026-12-23).

```bash
img=$(bash -c 'source lib/common.sh; load_pins; image_for_pin')
if [[ -z $img ]]; then echo 'FAIL(pack-flags) no image for BASALT_SHA — run ./build'; else
st=$(mktemp -d); declare -A sp=()          # stand-ins for the kept launchers whose default pack is not on disk (Plan 38)
while IFS=$'\t' read -r l p; do sp[$l]=$p; echo "stand-in: $l"; done < <(scripts/stand-in-packs "$st")
L() { PACK=${sp[${1#./}]:-${PACK:-}} "$@"; }   # L ./run-x …: run it, on its stand-in if it has one
for l in './run-qwen3.8-flash-next' './run-qwen3.8-flash-next --single' './run-inkling2-mini' './run-qwen4-35b-a3b' './run-deepseek-v4.1-flash' './run-mistral5-nano' './run-muse-glimmer1.5-30b' './run-hy4.1-flash' './run-two|muse' './run-two|qwen4'; do
  read -r -a cmd <<<"${l%%|*}"
  out=$(DRY_RUN=1 L "${cmd[@]}" 2>/dev/null)
  [[ $l == *'|'* ]] && out=$(sed -n "s/^\[${l#*|}\] //p" <<<"$out")     # ./run-two|<server>: that server's half of the dry run (Plan 35)
  pack=$(sed -n 's/^== pack:  \(.*\) ([0-9]* bytes, .*/\1/p' <<<"$out")
  read -r -a words < <(grep -o ' serve /models/.*' <<<"$out")     # serve, the pack, then the flags
  if [[ -z $pack || ${#words[@]} -lt 3 ]]; then echo "FAIL(pack-flags) $l: no pack or serve line in its dry run"; continue; fi
  docker run --rm --network none --user 1000:1000 -e NVIDIA_VISIBLE_DEVICES=void -v "$(dirname "$pack"):/models:ro" -w /opt/basalt \
    --entrypoint /opt/basalt/.venv/bin/python "$img" -c '
import sys
from serve.config import build_parser, parse_settings
from serve.engine.vision import model_plan
who, pack, *cli = sys.argv[1:]
try:
    a, _, file_words, cli_words = parse_settings(build_parser(), cli)
    plan = model_plan("/opt/basalt/bin/basalt", pack, None, file_words + cli_words)
    print("pack flags ok (%s: %s takes %s)" % (who, plan["arch"], " ".join(file_words + cli_words)))
except (ValueError, SystemExit) as e:
    if str(e) == "gpu 0: CUDA sees 0 of the 1 GPUs chosen":   # v0.8.0 on: flags parsed, no card to plan on
        print("pack flags ok (%s: the model of the pack takes %s; no card, no plan)" % (who, " ".join(file_words + cli_words)))
    else:
        print("FAIL(pack-flags) %s: %s" % (who, e))' "$l" "${words[@]:1}"
done; rm -rf "$st"; fi
```

**6. Server imports in the image** (Plan 01 T6). Imports every non-test `serve.*` module with the
image's venv, from `/opt/basalt`: a module that needs a file the image does not ship fails here
instead of at boot (`serve/engine/modelfile.py` imports `tools/model_file.py` through `sys.path` —
the 2026-11-04 boot failure, `context/pitfalls.md`). No GPU, `--network none`. Pass: one line
`imports ok (N serve modules)`, and from Plan 29 T1 (2026-12-15) one line about the server's packages: from v0.8.0
`basalt serve` first compares the venv with the versions `uv.lock` pins and does not start on a difference
(`serve/doctor.py`), so this step asks the same function and passes on `server env ok`; an older image has no such
check and the line says so. No image for `BASALT_SHA` is **fail**.

```bash
img=$(bash -c 'source lib/common.sh; load_pins; image_for_pin')
if [[ -z $img ]]; then echo 'FAIL(imports) no image for BASALT_SHA — run ./build'; else
docker run --rm --network none -w /opt/basalt --entrypoint /opt/basalt/.venv/bin/python "$img" -c '
import importlib, pkgutil, serve
names = [m.name for m in pkgutil.walk_packages(serve.__path__, "serve.") if ".tests" not in m.name]
bad = []
for n in names:
    try: importlib.import_module(n)
    except Exception as e: bad.append(f"FAIL(imports) {n}: {type(e).__name__}: {e}")
print("\n".join(bad) if bad else f"imports ok ({len(names)} serve modules)")
if "serve.doctor" not in names: print("server env: not checked, this engine has no serve.doctor (before v0.8.0)")
else:
    from serve.doctor import environment_problems
    print("\n".join("FAIL(server-env) " + p for p in environment_problems()) or "server env ok (the versions uv.lock pins)")'
fi
```

**Blind spots.** Steps 1–6 never boot. They cannot see a code path only a loaded model reaches, a
container that cannot reach the GPU or lock memory, a pack the engine refuses, or a port that is
already taken. Step 5 checks flag *names*, not values. Step 5b adds the values a model checks while it
parses its flags (Hy4-flash's `--kv int8`), per pack; a value checked only at load — a `--max-context`
past the pack's maximum, which `--gpu-plan` accepts — still shows only at boot.

**Build actually loaded.** Behavior is verified on a boot the owner runs (SERIES *Standing
Constraints*): the boot log must name the Basalt commit and the pack `./run-qwen3.8-flash-next` was asked for —
`./run-qwen3.8-flash-next` prints the image tag and pack path before it starts, and the record in the tracker quotes
both. A boot of the wrong image or pack passes every check above.

**Look at it.** `./run-qwen3.8-flash-next` output, the boot log and one real `/v1/chat/completions` reply on `:8700`
are read, not inferred, before a launcher task is `done`.

**Prerequisites:** `bash`, `git`, `python3` (with `jinja2` importable, for step 2c: 3.1.6 under
`/usr/bin/python3` 3.14.10 on 2026-12-04, Plan 23 T1), `shellcheck` 0.11.0 (`~/.local/bin`,
2026-11-05). **Every version here is a minimum, not a pin, and each is a reading of one named
shell** — no gate step enforces an exact version, and an unenforced exact prerequisite is what fails
closed later; **re-check in the shell that will use the answer**, which is what `distilled.md`
§ *This host: one sm_120 card, 125 GiB RAM* says and where the dated host inventory lives. Measured
2026-11-05 **in the agent's shell** (`python3 -VV`, `command -v python3`, `pyenv versions`):
`python3 3.12.16` at `~/.pyenv/versions/3.12.16/bin/python3`, pyenv `3.12.16` active via
`~/.pyenv/version`. Two other interpreters live on this box and answer different questions:
`/usr/bin/python3` is **3.15.0**, and the container image's is **3.12.3** (`distilled.md`
§ *Image build inputs: … the runtime base has no Python*). *(This line read `python3 (3.14.10 here)`
until 2026-11-05. It named no environment, so it asserted universality, and this shell contradicts it —
`3.14.10` is a real CPython release (python.org, 2026-10-25), so it may have been a true reading of an
unspecifiable shell; it is not re-derivable, so it is dropped from the requirement rather than argued
about. `pitfalls.md` § *A dated fact scoped to a shell I could not enter…* is the trap; the
`INTERPRETER=` echo added to step 1 is the structural cure.)*
Later steps add `docker` (**client** 29.9.2 measured here 2026-11-05 by `docker --version`; the
**daemon** is unverifiable from an agent session — socket owner-only — and `29.8.1` is the owner's
2026-11-04 reading), used as yourself — no `sudo`, which needs the
user in the `docker` group: **as of 2026-11-05 an agent session here is not** (`uid=1000
groups=1000,27`, socket `root:rtkit 660`), so steps 3–6 are **owner-run** — the agent writes the
command and records the pasted output, and a commit names the gate steps it could not run.

**Init baseline (2026-11-04):** step 1 pass over 0 tracked files (no counts printed), 1c
`SKIP(1c: no versions.env yet)` — not applicable until a task adds the pin file; step 2
`shellcheck ok` over an empty set. No files generated. *(Currency note 2026-11-05: this baseline predates
the `INTERPRETER=` echo now in step 1, so it carries no interpreter line; the same absence in any
pre-2026-11-05 capture means **not captured**, never **not required**.)*

### Rule B — Commit at every task boundary (or more often) <!-- hp:commit -->

**YOU MUST COMMIT BEFORE MARKING ANY TASK COMPLETE.** If you haven't committed, you haven't
finished.

1. Commit at the end of **every** task. Smaller intermediate commits are welcome. **Never wait
   for the plan to finish.**
2. One task per commit — do not batch tasks unless they are truly inseparable.
3. Message format: `[basalt][P<n>][T<n>][<topic>] <imperative summary>` — the sub-project scope
   (plan numbers repeat across `server/*` sub-projects), plan number (not zero-padded), task
   number, short area tag. Outside a plan: `basalt: <summary>`. Plan bookkeeping replaces the task
   tag: `[basalt][P<n>][plan] add <title>`, `[basalt][P<n>][revise] …`,
   `[basalt][P<n>][close] <title>: <outcome>`.
   - `[basalt][P1][T3][run] add ./run-qwen3.8-flash-next launcher for Flash-Next on :8700`
   - `[basalt][P1][T5][boot] record the owner boot of the DQ6_K pack`
4. **Tracker row in the same commit.** The row update — and any `context/` update the task
   produced — lands with the work. Stage explicit paths: `git add <paths>`, never `git add -A`.
5. The full project gate (Rule A) passes before every commit.
6. A change in observable behavior updates `README.md` in the same commit.
7. **Never push** — the human pushes after review. **No co-author trailers** unless asked.
8. Every task in a plan carries its `**Commit**:` line, so the reminder is baked in.

### Rule B2 — Git history is append-only <!-- hp:append-only -->

**Never rewrite a commit — not even the one you just made.** Banned unless the human explicitly
asks, in that moment:

| Banned | Why |
|---|---|
| `git commit --amend` | replaces a commit that may already be public |
| `git rebase` (any form) | rewrites every commit it touches |
| `git reset --hard`, any reset that drops a commit | discards history |
| `git push --force` / `--force-with-lease` | forces the rewrite onto everyone else |
| `git revert` | corrections are hand-written, not machine-generated |
| `git stash`, `git checkout -- <path>`, `git restore`, `git clean` on work you did not make | destroys someone else's uncommitted work |

1. A mistake in a commit — wrong content, wrong message, a claim that turned out false — is
   fixed by a **new commit** that says what was wrong and corrects it.
2. This holds **even when the commit looks unpushed.** Push state changes without you seeing it.
3. **Chain edit-then-commit with `&&`** so a failed edit can never be followed by a commit that
   claims it worked: `edit_files.sh && git commit -m "…"`.
4. **A commit message is a factual claim about the tree.** If it says a file was updated,
   re-read that file before writing the message.
5. **Append-only protects claims about the world, not scaffolding about the document.** A false
   assertion — a wrong figure, a transcript line a command never printed, a rule stated too flatly —
   can only be answered by a correction commit, because the assertion is the evidence. A broken
   **instrument** — a locator, a check, a scheme for naming rows — gets **deleted**, not annotated in
   perpetuity: keeping it with a warning attached leaves a thing nobody can trust and cannot remove.
   Delete the instrument and record what killed it as a measured case in `context/pitfalls.md`. Tell
   the two apart before you reach for a correction commit; mistaking the second for the first is how
   an artifact accretes defensive prose until it buries its own payload
   (`context/pitfalls.md` item 18).

> **Why this rule exists** (the incident behind it, in the project this skill came from,
> 2026-07-18): a scripted edit hit an assertion and wrote nothing, but the unchained `git commit`
> on the next line ran anyway — a commit whose message claimed updates it did not contain. It had
> already been pushed; "fixing" it with `--amend` diverged `main` from `origin/main` and forced a
> force-push. A follow-up commit would have cost nothing.


### Rule C — Plan lifecycle: `completed/` and `abandoned/` <!-- hp:lifecycle -->

1. When a plan and its tracker reach 100% (every row `done`, `skipped` or `invalid` with a
   reason; checklist ticked against evidence), move them **immediately**, in the same commit as
   the SERIES update, and fix links that pointed at the old path:
   ```bash
   mkdir -p context/plans/completed
   git mv context/plans/NN_name.md context/plans/completed/NN_name.md
   git mv context/plans/NN_name_tracker.md context/plans/completed/NN_name_tracker.md
   ```
2. **A partially complete plan does not move.**
3. A plan dropped before completion moves to `abandoned/` **with its reason recorded in
   SERIES.md**. A plan dropped without a stated reason gets re-attempted six months later by
   someone who doesn't know it failed.
4. Before starting a plan, every other `in-progress` plan must be listed in SERIES under
   *Currently Active*, or marked `blocked`/`deferred` there with a reason.
5. **A pending plan is a hypothesis, not a contract.** Before starting one, re-read it against
   what has landed since it was written; if anything it relies on changed, update it and add a
   `Revised` line.

### Rule D — Harvest the knowledge before you close the plan <!-- hp:harvest -->

A plan is not done when the code works. It is done when what you learned is on disk.

1. Record findings **as you go**, in the same commit as the task that found them. Where each
   kind of finding goes is defined in `context/AGENTS.md`.
2. Anything that took more than one attempt to understand or fix (not a formatter re-run)
   becomes a pitfall entry.
3. At close, check that every finding the tracker mentions actually landed.
4. **Never claim a finding is recorded unless the bytes are in the file.**

### Rule E — Evidence over assertion <!-- hp:evidence -->

1. **Reality is the oracle** — the running system, the upstream source, the measured output. A
   test that asserts our own values proves nothing about correctness.
2. **A plan premise is a claim.** When reality contradicts the plan: record the measurement, do
   what reality does, and mark the plan item `invalid` as written — in the tracker and in the
   commit body. Do not bend the code to the plan.
3. **Below the bar is a row, not a silence.** Anything left unfinished, unverified or
   disagreeing gets a Follow-ups row in the tracker, naming this plan or a later one.
4. "Inconclusive" is a valid, recordable outcome. Never round it up to a win.
5. **Cite the source of a fact by the exact command that showed it**, or by `path:line` for code. In prose
   this project keeps editing (plans, artifacts, knowledge pages) cite the **section name, never a line
   number** — a line citation rots on the next edit. The same holds for a `git log -S<anchor>` locator: it
   resolves only while the anchor string survives verbatim, and it can degrade with **no rename at all**,
   because `-S` fires on any change in the phrase's **occurrence count** — deleting an unrelated line that
   happened to quote the anchor is enough. So **prefer an identifier you already have** (a SHA, a path, a
   section name) over a locator, and never quote verbatim the literal whose count or match-set a check
   reports: that is editing the world to fix the instrument. Two measured cases, including one that broke
   one commit after being documented, are `context/pitfalls.md` item 18.
6. **A measurement taken over an explicit path list must carry its own total.** A path in
   `git diff --numstat -- <paths>` (or any `-- <paths>` form) that matches nothing contributes **nothing and
   reports nothing**, so a hand-assembled list silently under-counts: print the same sum with **no** pathspec
   beside it, or assert `paths given == paths matched`. And when a figure is retired, **sweep the section, do
   not grep the value** — ask of each numeral which command reproduces it at this commit, since the stale
   figure that survives a correction is usually one that was never wrong, only unreferenced. Both failure
   modes are recorded in `audit/wave0/t2-gate-and-checks.txt` § 7.
7. **A project-wide rule has one owner file.** Restate it elsewhere as a citation plus the named consequence
   for *that* file's reader; do not restate the prohibition itself. The reason is a failure mode, not tidiness:
   a shortened restatement tends to lose its qualifier, and **a ban that is too broad suppresses work instead
   of corrupting it** — it makes a later task skip a check it was required to run, so it fires no control,
   fails no test and never self-reports. (Observed 2026-11-05, T2: "never compare SHAs between these two
   repositories" was flat in two of three copies and contradicted the blob-SHA / `patch-id --stable` join that
   T2b and U12 require. Owner: `audit/index.md` § *If you are about to run something against upstream*, routed
   from `context/AGENTS.md`.) Corollary on hunting such copies: **grep for the claim, not the phrasing** — the
   third instance read "SHA comparison … is meaningless", which no `never compare` pattern would have found.
   The same applies to a **number a record copies**: cite the owner for an expected value rather than restating
   it, because a restated count becomes a second authority the moment the number legitimately moves, and an
   agent who sees it disagree with the live tool concludes drift rather than staleness. (Observed 2026-11-05:
   four places held `3 b` after the count moved to `5 b`: three live instructions, each fixed by citing the
   owner rather than restating the number, plus one stamped capture, annotated forward in its own notes section
   and never rewritten — rewriting it would retro-date the helpers into the task that captured it.)
   **Boundary: the owner is a named file**, so this applies only where the value's owner sits outside the file
   holding the copy. A check's own locally-owned expectation — § 6a's `PATHS=10`, a section's own `SCOPE_HITS`
   — stays a literal, and citation would delete it: a sentinel you replaced with a pointer can no longer fail,
   which is the opposite mistake and a worse one.

---

## Project Rules <!-- hp:project-rules -->

Project-specific rules, numbered **P1, P2, …**. They may tighten the core rules above, never
loosen them. This section belongs to the project; `hands-plan resync` never rewrites it.

- **P1 — One worktree, two writers: the agent keeps the tree clean.** The owner runs the GPU, docker
  and boot steps **in this same worktree**, so an agent's uncommitted files are always at risk of being
  swept into his commit (done to us on 2026-11-05 by `b308244` — *corrected 2026-11-04 PST: that
  commit was the host agent session's, not the owner's (`0b1efb6`); the rule holds for any second
  writer, agent or human*; see
  `context/pitfalls.md` § *A shared worktree has no such thing as "my uncommitted edits are private"*).
  Therefore: (a) an agent stages **explicit paths** the moment a logical unit finishes —
  `git add <paths>`, never `-A`/`-a` — and never ends a turn with `context/` or plan files dirty while
  the owner is live; (b) every handoff ends with a `dirty: <paths> (mine, in progress)` line naming
  whatever is still uncommitted; (c) before editing a plan, tracker or `context/` file, re-read the
  **current** text rather than trusting what the agent last wrote, because a collision is invisible in
  git and visible only as a sentence that contradicts itself; (d) after a collision, **fix forward** —
  HEAD is ground truth, the other writer's verdict and measurements stay verbatim, and disagreement is
  added as a dated, attributed note. Rule B2's bans (`--amend`, `revert`, `restore`, `stash`, `clean`
  on work you did not make) make every undo-based "fix" worse than the collision.

---

## Series-Scoped Rules <!-- hp:series-rules -->

When several plans share a decision rule (how to reuse code across components, a format both
sides must agree on, an extraction strategy), write it **once** as `context/plans/<TOPIC>_RULES.md`
naming the plan range it governs, link it from each of those plans' headers and from SERIES, and
retire it when the series closes.

Red flag in any plan: **"copy from X" / "port from X" without saying whether the code is
extracted to a shared home, kept where it is, or used only as a reference.** Fix the plan first.

---

## Content Style <!-- hp:style -->

- **Bold** for important terms; `code` for file names, identifiers and commands.
- Dates are ISO `YYYY-MM-DD`, taken from `date +%F` — never guessed.
- Code blocks always carry a language (` ```bash `, ` ```bash `).
- Cross-reference plans as "Plan N" or "Plan N T2"; cite sources as `path/file:line`.
- Dense, no fluff — but never so compressed a detail is lost.

---

## Templates & History <!-- hp:templates -->

- New plan: copy `NN_example.md` → `NN_name.md` and `NN_example_tracker.md` →
  `NN_name_tracker.md` (drop their first-line `hands-plan` stamp), take the number from SERIES,
  fill every section, add the SERIES row, and bump **Next free plan number**.
- For real examples of the live format, browse `context/plans/completed/` — newest first.
