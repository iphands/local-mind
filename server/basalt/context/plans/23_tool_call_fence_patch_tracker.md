# Plan 23 — Local patch: a fence the thinking left open does not turn the answer's tool calls into text — Tracker

## Overview

- Status: 0% complete (0/5 tasks)
- Start date: — (set when T1 starts)
- Plan: `context/plans/23_tool_call_fence_patch.md`
- Evidence: the table below. The replays ran on throwaway copies of `vendor/basalt/serve` at `fb5945a`
  with the host's `python3` 3.14.10 (`jinja2` 3.1.6); the stored message they replay is the owner's
  session text and is kept nowhere in this repository.

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then
   `23_tool_call_fence_patch.md`.
2. Environment: `python3` with `jinja2` for gate step 2c; `vendor/basalt` checked out at `BASALT_SHA`
   (`PREFLIGHT_ONLY=1 ./build` does it). No GPU, no model.
3. Ordering: T1 and T4 are the agent's and need nothing from the owner. T2 needs the owner's `./build`
   (one rebuild can carry Plan 22's `Dockerfile` change too, if that has landed). T3 needs T2's image.
   T5 last.
4. Commit per task as `[basalt][P23][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**.
5. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: the patch, gate step 2c, README | `patches/0002-held-fence-calls.patch`, `context/plans/RULES.md`, `README.md` | pending | |
| 2 | T2: the owner's rebuild; the image carries the patch | tracker, `README.md` | pending | |
| 3 | T3: the owner's `./run-qwen4` boot and a client turn with tool calls | tracker | pending | |
| 4 | T4: the upstream issue draft | plan § *Appendix* | pending | |
| 5 | T5: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-04 | Row 1. The stored message (`reasoning` part + `</think>` + `text` part) fed to `OutputParser(thinking=True, stream_tools=…)` at widths 1, 11 and whole, on the unpatched copy and on the patched one | unpatched: `calls=[]`, `<tool_call>` in content, all six combinations; patched: `todowrite, subagent, subagent, read, read, read`, no tag in content, all six. Unpatched with thinking line 27 changed from `` ```" `` to `` ``` ``: the same six calls | 6 + 6 + 1 | no spread: the parser is deterministic |
| 2026-12-04 | Row 2. `git -C vendor/basalt apply --check --verbose <the diff>` | `Checking patch serve/frontend.py...`, exit 0 | 1 | on `fb5945a`, clean checkout |
| 2026-12-04 | Row 3. `python3 -B -m unittest <module>` for each of the 73 files under `serve/tests` matching `OutputParser\|frontend\|tool_call\|fence`, 100 s limit each, unpatched copy and patched copy | 1,562 tests; per-file result lines identical between the two copies; 67 files `OK`; 6 fail in both (`test_deepseek41_dialect`, `test_deepseek_context`, `test_detok`, `test_image_sources`, `test_quoted_tool_tags`, `test_server`): `test_deepseek41_dialect`, `test_detok`, `test_quoted_tool_tags` and `test_server` on `ModuleNotFoundError: No module named 'regex'`, the other two on `FileNotFoundError` for a path the copy does not hold (only `serve/` and `tools/` were copied) | 1 each | `test_quoted_tool_tags` did not import on the host, so it tested nothing here: T2 runs it in the image. The whole suite in one process did not finish in 540 s on the unpatched copy; cause not looked for |
| 2026-12-04 | Row 4. The project gate, steps 1–6 with 5b, before any change of this plan, agent's shell | 1a/1b/1c pass (`PRODUCT_B=8 AUDIT_B=5`, `CLASSIFIED=15`, `env ok`), 2 and 2b `shellcheck ok`, 3 `preflight ok`, 5 `flags ok (3 engine, 15 server: 142 engine flags known)`, 5b five `pack flags ok` lines, 6 `imports ok (58 serve modules)`; **step 4 red**: `FAIL(dry:qwen4) missing: --max-running 3` and `FAIL(dry:qwen4) missing: --reasoning-effort high` | 1 | image `iphands/basalt-blackwell:cu1343-sm120`. The two failures are the owner's uncommitted `run-qwen4` lines (`PARALLEL=6`, `EFFORT=xhigh`): `HEAD`'s `run-qwen4`, run from a directory of symlinks to this project, prints both words. `docker` answered here, unlike the 2026-11-05 reading in `RULES.md` |

## Notes / Deviations

- 2026-12-04: gate step 4 was red before this plan touched anything (Evidence row 4), from a file this
  plan does not own. Every gate run of this plan reports step 4 as it finds it and says whether the
  only failures are those two lines.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| A call written inside unclosed thinking is also lost to a miscounted fence | the reasoning state asks `_in_code()` of the thinking's own fences; the patch leaves it | the upstream issue (T4); a later plan if upstream declines |
| Drop or re-fit `patches/0002` at each repin | `./build` refuses a patch that does not fit; gate step 2c fails when upstream fixes the leak itself | the repin plan of the day |
