# Plan 23 — Local patch: a fence the thinking left open does not turn the answer's tool calls into text

> **Status**: in-progress
> **Created**: 2026-12-04
> **Depends on**: Plan 12 T1 (`patches/`, the Dockerfile step, `./build`'s fit check); Plan 21 T2 (the pin `fb5945a` and its image)
> **Goal**: the image is built from the pinned commit plus a second local patch, to `serve/frontend.py`, so that a code fence miscounted in the model's thinking no longer makes the server send the answer's tool calls as plain text; an upstream issue is drafted for the owner to file.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Carry a one-file patch to Basalt's output parser, prove it model-free in the gate, and hand
upstream the report.

**Deliverables**:
1. `patches/0002-held-fence-calls.patch`; gate step 2c (the patched parser takes the call, the unpatched
   one does not, upstream's fence tests pass patched); `README.md`.
2. The owner's rebuild; the image's label names the patch; the image's own venv runs upstream's parser
   tests and the probe.
3. One owner boot of `./run-qwen4` on that image with a client turn that makes tool calls.
4. An upstream issue draft (§ *Appendix*), filed by the owner.
5. Facts harvested into `context/`.

**Estimated effort**: Small (2 h of agent work; one owner build, one boot).

---

## Scope

**In**: `patches/0002-held-fence-calls.patch` (new), the gate step and Prerequisites in
`context/plans/RULES.md`, `README.md`, plan bookkeeping, `context/`.
**Out**: `Dockerfile`, `build`, `versions.env`, every launcher (the patch rides the mechanism Plan 12
built, so nothing there changes); the thinking-side half of the same defect (§ *Rejected Claims*, tracker
Follow-ups); the Opencode agent prompt whose fenced example the model quoted; filing the issue (the owner
does). `vendor/basalt` is never edited: the patch is applied inside the build.
If a fix needs to cross this line, **stop** and record the blocker in the tracker.

---

## Context

2026-12-04, the owner's Opencode session against `./run-qwen4` (Qwen4-35B-A3B, image
`cu1343-sm120-fb5945a`): one assistant turn showed six tool calls (`todowrite`, two `subagent`, three
`read`) as raw `<tool_call><function=…>` text. None ran; the turn ended `finish: stop`. The owner asked
what happened, then chose a local patch plus an upstream report.

Read from Opencode's store (`opencode/container_data/local/share/opencode/opencode.db`, table
`session_part`, read-only): the message has two parts, a `reasoning` part of 40,357 characters and a
`text` part of 5,568 that holds all six calls. So the server sent them as answer text; the client did
nothing wrong. Replaying those two parts through `vendor/basalt/serve/frontend.py` at `fb5945a` gives no
call at any chunk width, with `stream_tools` on or off.

Cause, in three steps:

1. In its thinking the model quoted a fenced block from its agent prompt and closed the quotation on the
   fence line: `` ```" ``. `CodeTracker._track` follows CommonMark, where a fence line with text after
   the run closes nothing. Each later fence line of the thinking then paired off by one (ten fence lines;
   the tenth "opened" a block), so the thinking ended inside a fence that was never there.
2. At `</think>` the parser keeps the open fence on purpose: `_reset_track(keep_fence=True)`, upstream
   commit `81f52ae1c`, "a fence the thinking ends inside still holds the answer".
3. In the answer, a `<tool_call>` inside a code fence is a quoted example and goes out as text.

The same replay with that one line as a clean `` ``` `` gives all six calls.

### Pre-Identified Bug/Issue

A synthetic reproduction (no session text), on the pinned tree, host `python3` 3.14.10 with `jinja2`
3.1.6, 2026-12-04:

```bash
$ (cd vendor/basalt && python3 -B - <<'PY'
import sys
sys.path.insert(0, ".")
from serve.frontend import OutputParser
CALL = "<tool_call>\n<function=write>\n<parameter=path>\nfile.txt\n</parameter>\n</function>\n</tool_call>"
THINK = 'The prompt says: "call it like\n```\nwrite(path="file.txt")\n```"\n\nSo I will call it.\n</think>\n\n'
for label, think in (("quote after the closing fence", THINK), ("clean closing fence", THINK.replace('```"', '```'))):
    p = OutputParser(thinking=True, tools=[{"name": "write", "parameters": {"properties": {"path": {"type": "string"}}}}])
    evs = p.feed(think + "On it.\n\n" + CALL) + p.finish()
    print("%-30s calls=%s tag_in_content=%s" % (label, [e.call.name for e in evs if e.kind == "tool_call"],
          "<tool_call>" in "".join(e.text for e in evs if e.kind == "content")))
PY
)
quote after the closing fence  calls=[] tag_in_content=True
clean closing fence            calls=['write'] tag_in_content=False
```

### Why a held-fence flag, patched at build time

- **Mark the fence the thinking left open, and do not let it hide a call in the answer.** A flag `_held`
  is set at `</think>` when a fence is carried over and cleared when the answer closes that fence. The
  answer's own check asks `_in_code(held=False)`. Fence lines still pair up as upstream wants, so the
  case upstream wrote the carry-over for (the answer closes the thinking's block, then calls) is
  unchanged.
- **Rejected: accept `` ```" `` as a closing line.** It fixes this one spelling. A thinking can leave an
  odd fence count in other ways (a fence line quoted in prose, a block the model never closes), and each
  would leak the calls again.
- **Rejected: drop the fence at `</think>`** (`keep_fence=False`). It breaks upstream's own test
  `FenceTheThinkingEndedInside.test_a_call_after_it_is_a_call`: the answer's closing line would then open
  a block and hide the call after it.
- **Rejected: change the Opencode agent prompt only.** The fenced example invites the quotation, but the
  parser stays one stray fence away from eating a turn.
- **Applied from `patches/`, `vendor/basalt` untouched**, as Plan 12 decided; same image tag, the
  `ai.basalt.patches` label names both patches.

### Key Facts

`[SOURCE]` rows are `vendor/basalt` at `fb5945a`.

| Fact | Value | How confirmed |
|---|---|---|
| The leaked turn is a `text` part | message `msg_2423745ac001…`: part 0 `reasoning` (40,357 chars), part 1 `text` (5,568 chars, 6 `<tool_call>`, 6 `</tool_call>`), `finish: stop` | `sqlite3` read-only on `opencode.db`, 2026-12-04 |
| Fence lines in that thinking | ten; the second is `` ```" `` | same query, 2026-12-04 |
| Replay of the stored parts, unpatched | 0 calls, tags in content, at widths 1 / 11 / whole, `stream_tools` on and off | scratch replay, 2026-12-04, tracker Evidence row 1 |
| A closing fence line takes no trailing text | `if run >= len(self.fence) and not s[run:].strip()` | `[SOURCE]` `serve/frontend.py`, `CodeTracker._track` |
| The fence survives `</think>` | `self._reset_track(keep_fence=True)`; no flag turns it off | `[SOURCE]` `serve/frontend.py`, `OutputParser.feed`; `git log -S'keep_fence'` → `81f52ae1c` |
| A call opener inside code is text | `in_code = self._in_code()` then `Event("content", …)` | `[SOURCE]` `serve/frontend.py`, `OutputParser.feed`, content state |
| Other users of the tracker | `serve/models/inkling2.py` `_XmlCalls` calls `_reset_track()`, `_snap`, `_restore`, `_in_code()` with no argument: unchanged by the patch | `grep -rn '_in_code(\|_reset_track(' serve`, 2026-12-04 |
| The patch | 1 file, 4 hunks; `git apply --check` passes on the pinned tree | 2026-12-04, tracker Evidence row 2 |
| Patched replay of the stored parts | 6 calls, no tag in content, same widths and modes | tracker Evidence row 1 |
| Upstream's parser tests, patched against unpatched | 73 test files that touch the parser, 1,562 tests: the same result per file; 67 files `OK`, 6 fail both ways: 4 on `ModuleNotFoundError: regex` (host), 2 on a file outside `serve/` and `tools/` that the copy does not hold | per-file `python3 -B -m unittest`, 2026-12-04, tracker Evidence row 3 |
| The image ships `serve/tests` and `regex` | `COPY --from=build /opt/basalt/serve`, `pip install -r requirements.txt` | `[REPO]` `Dockerfile`, runtime stage |
| `docker` answers in the agent's shell today | gate steps 3–6 ran here on 2026-12-04 | tracker Evidence row 4; `RULES.md` § *Project gate* → Prerequisites records the 2026-11-05 reading, which stands for that day |

### Rejected Claims

- **"Opencode failed to parse the tool calls."** No: the server sent them as content (`text` part,
  `finish: stop`). Do NOT look for the fix in the client or in `./run-qwen4`.
- **"The owner's `PARALLEL=6` / `EFFORT=xhigh` edit caused it."** No: the replay needs no engine. More
  thinking makes a stray fence more likely; it is not the defect.
- **"The patch should also fix a call written inside unclosed thinking."** The same phantom fence blocks
  that path (`opens = not self._in_code() and not self.line.strip()`), but there the fence is the
  thinking's own and nothing marks it as wrong. Out of scope; it is in the upstream draft and the
  tracker's Follow-ups. Do NOT widen `held=False` to the reasoning state without a design.

---

## Step-by-Step Tasks

### T1: the patch, gate step 2c, `README.md`

**File**: `patches/0002-held-fence-calls.patch` (new), `context/plans/RULES.md`, `README.md`,
`context/pitfalls.md`, `context/distilled.md`

**What to do**: add the patch: a unified diff with `a/` `b/` prefixes to `serve/frontend.py`, headed by
what it does and the commit it fits. Four hunks, seven edits: the `_held` class attribute; `_reset_track` sets it
from the kept fence; `_snap`/`_restore` carry it; `_track` clears it where a fence closes;
`_in_code(self, held=True)`; the content state calls `_in_code(held=False)`. No `Dockerfile` or `build`
edit: both take every `patches/*.patch`. `RULES.md`: new gate step **2c** after 2b — export `serve/` and
`tools/` of `vendor/basalt` twice to a temp directory, apply the serve-side hunks of `patches/*.patch`
to one, run the probe in both (unpatched: text; patched: call) and upstream's
`serve.tests.test_content_fences` on the patched copy; Prerequisites gain `jinja2` for `python3`.
`README.md`: the patches paragraph names the second patch. Record the trap and the fact (Rule D.1).

**Verify**:
```bash
# gate step 2c → "patched parser ok (2 patches: unpatched text, patched call, fence tests OK)"
# negative control: step 2c with patches/0002 moved aside → FAIL(2c) the patched parser does not take the call
PREFLIGHT_ONLY=1 ./build 2>&1 | grep 'patch fits'   # → two lines, 0001-… and 0002-…
# + the full project gate
```
Expected: the three lines above; the gate otherwise as it was before the task.

**Commit**: `[basalt][P23][T1][patch] add the held-fence patch to the output parser and gate step 2c`

### T2: the owner's rebuild; the image carries the patch

**File**: tracker (Evidence), `README.md` (the label line)

**What to do**: the owner runs `./build`. Then, on the new image:

**Verify**:
```bash
img=$(bash -c 'source lib/common.sh; load_pins; image_for_pin')
bash -c 'source lib/common.sh; image_patches "$1"' _ "$img"      # → both patch names, each with its hash
docker run --rm --network none -w /opt/basalt --entrypoint /opt/basalt/.venv/bin/python "$img" \
  -m unittest serve.tests.test_content_fences serve.tests.test_call_in_thinking \
  serve.tests.test_quoted_tool_tags serve.tests.test_stray_backtick 2>&1 | tail -3   # → OK
docker run --rm --network none -w /opt/basalt --entrypoint /opt/basalt/.venv/bin/python "$img" \
  -c 'from serve.frontend import CodeTracker; print("held" in CodeTracker._in_code.__code__.co_varnames)'   # → True
# + the full project gate on the new image
```
Expected: the label names `0002-held-fence-calls.patch`; `OK`; `True` (the image's parser is the patched
one, Rule A.3).

**Commit**: `[basalt][P23][T2][image] record the owner's rebuild with the held-fence patch`

### T3: the owner's `./run-qwen4` boot and a client turn with tool calls

**File**: tracker (Evidence)

**What to do**: the owner recreates the container on the new image and runs an Opencode turn that calls
tools. Record the image tag `./run-qwen4` printed, the label, and the request's `end=` line.

**Expected observation**:
- **Confirms if**: the turn's tool calls run (Opencode `tool` parts, no `<tool_call>` in a `text` part).
- **Refutes if**: a `text` part holds `<tool_call>` again — then read its `reasoning` part for the fence
  count before anything else.
- **Within noise if**: no leak shows. The leak needs a miscounted fence in the thinking, which one turn
  rarely has; T2's probe is the proof of the fix, this task shows the image serves.

**Commit**: `[basalt][P23][T3][boot] record the owner's ./run-qwen4 boot on the patched image`

### T4: the upstream issue draft

**File**: this plan, § *Appendix: upstream issue draft*

**What to do**: write the draft: title, the synthetic reproduction and its output, expected against
actual, the cause in upstream's own terms, the candidate diff, and the thinking-side case the patch does
not cover. No session text, no host names. The owner files it; the agent posts nothing (vendor
`AGENTS.md`: nothing is published without the user's approval).

**Verify**: the draft's reproduction is the command of § *Pre-Identified Bug/Issue* and prints the two
lines quoted there; `grep -c 'neckbeard\|cosmo\|opencode' ` over the appendix → 0.

**Commit**: `[basalt][P23][T4][issue] draft the upstream report for the held-fence call leak`

### T5: harvest and close

**File**: `context/pitfalls.md`, `context/distilled.md`, tracker, `SERIES.md`

**What to do**: check that T1's entries match what T2 and T3 showed; add what they taught; Follow-ups
complete; move the plan (Rule C).

**Verify**: the entries are on disk, re-read; the gate passes.

**Commit**: `[basalt][P23][close] held-fence patch: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `patches/0002-held-fence-calls.patch` | new: `_held` in `CodeTracker`, `_in_code(held=False)` in the content state | P0 |
| `context/plans/RULES.md` | gate step 2c; `jinja2` in Prerequisites | P0 |
| `README.md` | the second patch, and the label once the image is built | P1 |
| `context/pitfalls.md`, `context/distilled.md` | the trap and the fact | P1 |

---

## Open Questions / Risks

1. **Risk: a quoted call becomes a real one.** If the thinking truly ends inside a code block and the
   answer writes a whole `<tool_call><function=…>` in that same block before closing it, the patched
   parser runs it. *Mitigation*: it needs the model to end its thinking mid-block **and** quote a
   complete call there; upstream has no test for it, and the leak this plan fixes was observed. Named in
   the upstream draft so upstream can choose differently.
2. **Risk: the patch stops fitting at a repin.** `serve/frontend.py` changes often. *Mitigation*:
   `./build` refuses a patch that does not fit, and gate step 2c fails if the unpatched parser stops
   leaking (upstream fixed it: drop the patch) or the patched one stops taking the call.
3. **Risk: gate step 2c depends on the host's `python3` having `jinja2`.** *Mitigation*: the step says so
   by name when the import fails; T2 runs the same proof inside the image.
4. **Question: does upstream want this rule or another?** *How we'll settle it*: the owner files the
   draft; the answer decides whether `0002` is dropped, replaced or kept at the next repin.
5. **Risk: a second writer is live in this worktree** (Plan 22's uncommitted `Dockerfile`, `SERIES.md`
   and plan files; the owner's `run-qwen4`). *Mitigation*: Rule P1 — explicit paths, and `SERIES.md`
   staged by this plan's hunks only.

---

## Verification Checklist

- [x] T1: gate step 2c prints `patched parser ok (2 patches: …)`; with `0002` moved aside it prints `FAIL(2c)` — tracker Evidence rows 5 and 6 (the control ran from a directory whose `patches/` holds only `0001`; the repository's file was not moved)
- [x] T1: `PREFLIGHT_ONLY=1 ./build` prints `== patch fits: 0002-held-fence-calls.patch` — tracker Evidence row 7
- [x] T2: the image for the pin is labelled with `0002-held-fence-calls.patch:<hash>`, and its venv runs the four test modules `OK` and prints `True` for the patched `_in_code` — tracker Evidence row 10
- [ ] T3: `./run-qwen4` serves on that image and a client turn's tool calls run
- [ ] T4: the draft is in § *Appendix*, holds no session text, and the owner has it — the draft is written and checked (tracker Evidence row 8); unticked until the owner has filed it or declined to
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)

---

## Appendix: upstream issue draft

For `jesdga95/basalt`. The owner files it; nothing here was posted by an agent. It holds no session text.

**Title**: A code fence left open in the thinking turns every tool call of the answer into text

**Version**: `main` at `fb5945a3`; the carry-over is from `81f52ae1c` ("serve: a fence the thinking ends
inside still holds the answer"). Model: Qwen4-35B-A3B, thinking on, tools in the request.

**What happened**: a coding client sent a turn with tools; the model thought, closed `</think>`, wrote one
sentence and six well-formed `<tool_call>` blocks. The response carried all six in `content` and no
`tool_calls`, `finish_reason: "stop"`. The client showed the raw tags and ran nothing.

**Why**: in its thinking the model quoted a fenced block from its system prompt and closed the quotation on
the fence line, `` ```" ``. `CodeTracker._track` follows CommonMark, so that line closes nothing; every later
fence line of the thinking then pairs off by one and the thinking ends inside a block that is not there.
`_reset_track(keep_fence=True)` carries it over `</think>`, and the content state reads each `<tool_call>` as
a quoted example. One stray fence line anywhere in a long thinking is enough, and the cost is the whole
turn.

**Reproduction** (no engine; from the repository root, `python3` with `jinja2`):

```python
import sys
sys.path.insert(0, ".")
from serve.frontend import OutputParser
CALL = "<tool_call>\n<function=write>\n<parameter=path>\nfile.txt\n</parameter>\n</function>\n</tool_call>"
THINK = 'The prompt says: "call it like\n```\nwrite(path="file.txt")\n```"\n\nSo I will call it.\n</think>\n\n'
for label, think in (("quote after the closing fence", THINK), ("clean closing fence", THINK.replace('```"', '```'))):
    p = OutputParser(thinking=True, tools=[{"name": "write", "parameters": {"properties": {"path": {"type": "string"}}}}])
    evs = p.feed(think + "On it.\n\n" + CALL) + p.finish()
    print("%-30s calls=%s tag_in_content=%s" % (label, [e.call.name for e in evs if e.kind == "tool_call"],
          "<tool_call>" in "".join(e.text for e in evs if e.kind == "content")))
```

```text
quote after the closing fence  calls=[] tag_in_content=True
clean closing fence            calls=['write'] tag_in_content=False
```

**Expected**: `calls=['write']` in both.

**A second case, same cause, not fixed by the diff below**: a call written inside thinking that never
closes. With the same `THINK` minus its `</think>` and the call on its own line after it, the first form
gives `calls=[] tag_in_reasoning=True`, the second `calls=['write'] tag_in_reasoning=False`: the reasoning
state asks `_in_code()` of the same miscounted fences.

**What we run locally** (one file, fits `fb5945a3`): the fence carried over `</think>` is marked until the
answer closes it, and the answer's call check does not count a marked fence. Fence lines still pair up as
`81f52ae1c` wants. Under the server's pinned requirements, the 73 files of `serve/tests` that touch the
parser (1,571 tests) give the same result per file with and without the diff: 71 `OK`, among them
`test_content_fences`, `test_call_in_thinking`, `test_quoted_tool_tags` and `test_stray_backtick`; the
other two (`test_deepseek_context`, `test_image_sources`) stop on errors either way in our container.
What it gives up: if the thinking
truly ends inside a block and the answer writes a whole call in that block before closing it, that call
now runs. You may prefer another rule — for instance a closing fence line that tolerates trailing
punctuation, or a carry-over only when the answer's first lines continue the block.

```diff
--- a/serve/frontend.py
+++ b/serve/frontend.py
@@ -1310,18 +1310,20 @@
 
     fence, line, par_runs, par_open = "", "", 0, False
     _prev_blank, _indented = False, False
+    _held = False           # the open fence is one the thinking left open, and the answer has not closed it
 
     def _reset_track(self, keep_fence: bool = False) -> None:
         """Forget the current line and the open spans; `keep_fence`: the fence the text is inside still holds."""
         self.fence = self.fence if keep_fence else ""
+        self._held = bool(self.fence)
         self.line, self.par_runs, self.par_open = "", 0, False
         self._prev_blank, self._indented = False, False
 
     def _snap(self) -> tuple:
-        return (self.fence, self.line, self.par_runs, self.par_open, self._prev_blank, self._indented)
+        return (self.fence, self.line, self.par_runs, self.par_open, self._prev_blank, self._indented, self._held)
 
     def _restore(self, snap: tuple) -> None:
-        self.fence, self.line, self.par_runs, self.par_open, self._prev_blank, self._indented = snap
+        self.fence, self.line, self.par_runs, self.par_open, self._prev_blank, self._indented, self._held = snap
 
     def _track(self, text: str) -> str:
         """Follow the answer text that has gone out: the open code fence (``` or ~~~), the current line, the runs of
@@ -1338,7 +1340,7 @@
                     # opened it, with no trailing non-whitespace text (so ``` inside ```` or ```python cannot close it).
                     run = len(s) - len(s.lstrip(self.fence[0]))
                     if run >= len(self.fence) and not s[run:].strip():
-                        self.fence = ""
+                        self.fence, self._held = "", False
                 elif s[:3] in ("```", "~~~"):
                     run = len(s) - len(s.lstrip(s[0]))
                     if (s[0] * 3) not in s[run:]:
@@ -1385,9 +1387,12 @@
         """The current line is part of an indented code block: four spaces or a tab, after a blank line or another such line."""
         return (self._prev_blank or self._indented) and self.line.startswith(("    ", "\t"))
 
-    def _in_code(self) -> bool:
-        """The text so far leaves the next character inside a code fence, an indented code block, or inline code."""
-        if self.fence or self._in_indented_block():
+    def _in_code(self, held: bool = True) -> bool:
+        """The text so far leaves the next character inside a code fence, an indented code block, or inline code.
+        `held=False`: a fence the thinking left open, which the answer has not closed, does not count. The thinking's
+        fence lines do not always pair up (a closing line with a quote after it opens nothing and closes nothing), and
+        a fence miscounted there would turn every call of the answer into text."""
+        if (self.fence and (held or not self._held)) or self._in_indented_block():
             return True
         line_runs = self._backtick_runs(self.line)
         if self.par_runs % 2 == 1 and self.par_open:
@@ -1801,7 +1806,7 @@
                 # an opener inside a code fence or inline code is a quoted example: text, decided by the text before it
                 snap = self._snap()
                 self._track(self.buf[:i])
-                in_code = self._in_code()
+                in_code = self._in_code(held=False)
                 self._restore(snap)
                 if in_code:
                     out.append(Event("content", self._track(self.buf[:i + len(CALL_START)])))
```
