# Plan 23 — Local patch: a fence the thinking left open does not turn the answer's tool calls into text — Tracker

## Overview

- Status: 60% complete (3/5 tasks)
- Start date: 2026-12-04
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
| 1 | T1: the patch, gate step 2c, README | `patches/0002-held-fence-calls.patch`, `context/plans/RULES.md`, `README.md`, `context/pitfalls.md`, `context/distilled.md` | done | The patch (`9b8185403b41`), 4 hunks, fits `fb5945a` by `git apply --check` and by the Dockerfile's `patch -p1 --fuzz=0` on an export. Gate 1a/1b/1c, 2, 2b, 2c, 3, 5, 5b, 6 pass; step 4 prints only the two `FAIL(dry:qwen4)` lines of Evidence row 4. Not in any image yet: T2. |
| 2 | T2: the owner's rebuild; the image carries the patch | tracker, `README.md`, `context/distilled.md` | done | The owner's `./build` of 2026-12-04 11:51 PST: image `1afdf20fb307`, label names both patches, `0002` with `9b8185403b41`. In it: the four test modules `OK` (37 tests), the patched `_in_code`, the probe gives the call. Gate 1a/1b/1c, 2, 2b, 2c, 3, 4, 5, 5b, 6 pass on it, no `FAIL` line. Evidence row 10. |
| 3 | T3: the owner's `./run-qwen4` boot and a client turn with tool calls | tracker | blocked | Half recorded: the boot of 2026-12-04T19:52:39Z is on the patched image and its parser is the patched one (Evidence row 11). **Blocked on the owner**: no request had been served when the row was written, so no client turn with tool calls has been seen on this image. Read the next turn from `opencode.db` (tool parts present, no `text` part holding `<tool_call>`). |
| 4 | T4: the upstream issue draft | plan § *Appendix: upstream issue draft* | done | Written; its reproduction run on the unpatched pin prints the two quoted lines, and the thinking-side variant prints the two lines the draft cites. The owner files it (Follow-ups). |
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
| 2026-12-04 | Row 5. Gate step 2c, from the project root, `patches/` holding `0001` and `0002` | `unpatched: calls=[] tag_in_content=True`, `patched: calls=['write'] tag_in_content=False`, `serve.tests.test_content_fences (patched): OK`, `patched parser ok (2 patches: unpatched text, patched call, fence tests OK)` | 1 | host `python3` 3.14.10, `jinja2` 3.1.6 |
| 2026-12-04 | Row 6. Negative control: the same block from a temp directory with `patches/` = `0001` only and `vendor` a link to this project's | `patched: calls=[] tag_in_content=True`, `FAIL(2c) the patched parser does not take the call`, no `ok` line | 1 | the control fires (R5) |
| 2026-12-04 | Row 7. `PREFLIGHT_ONLY=1 ./build` | `== patch fits: 0001-buffered-io-switch.patch`, `== patch fits: 0002-held-fence-calls.patch`, `preflight ok` | 1 | `vendor/basalt` clean after it |
| 2026-12-04 | Row 8. The draft's reproduction, run from `vendor/basalt` at `fb5945a`; then the same with no `</think>` and the call on its own line | `quote after the closing fence  calls=[] tag_in_content=True` / `clean closing fence            calls=['write'] tag_in_content=False`; variant: `calls=[] tag_in_reasoning=True` / `calls=['write'] tag_in_reasoning=False` | 1 each | `grep -ci 'neckbeard\|cosmo\|opencode'` over the appendix → 0 |
| 2026-12-04 | Row 9. Before any rebuild: in the image for the pin (`iphands/basalt-blackwell:cu1343-sm120`, label `0001-buffered-io-switch.patch:9749aedd8f99`), `--network none`, uid 1000, the image's venv: each of the 73 parser test files by `python -B -m unittest`, 150 s limit; once as shipped, once with an export of `serve/` and `tools/` at `fb5945a` plus `patches/0002` mounted read-only over `/opt/basalt/serve` and `/opt/basalt/tools` | both runs: 73 files, 1,571 tests, 71 `OK`, per-file lines identical; `test_deepseek_context` (errors=1) and `test_image_sources` (errors=2) fail in both. Patched run: `test_content_fences` 8 `OK`, `test_call_in_thinking` 11 `OK`, `test_quoted_tool_tags` 7 `OK`, `test_stray_backtick` 11 `OK`; `PATCHED_IN_CODE=True` (as shipped: `False`) | 1 each | closes row 3's gap: `test_quoted_tool_tags` runs here. This is the patched **file** in the image's environment, not a patched **image**: T2 still needs the owner's `./build`. The cause of the two failing files was not looked for |
| 2026-12-04 | Row 10. The owner's `./build` (log `captures/build_2026-12-04_fb5945a.log`, untracked: `== applying 0002-held-fence-calls.patch`, `writing image sha256:1afdf20fb307…`). Then, agent's shell, on `image_for_pin` = `iphands/basalt-blackwell:cu1343-sm120` (id `1afdf20fb307`, created 2026-12-04T11:51:44-08:00; `:cu1343-sm120-fb5945a` and `:latest` are the same id): `image_patches`; `docker run --rm --network none … python -B -m unittest serve.tests.test_content_fences serve.tests.test_call_in_thinking serve.tests.test_quoted_tool_tags serve.tests.test_stray_backtick`; the `co_varnames` check; the probe of gate step 2c on the image's own `serve/`; the project gate | label `0001-buffered-io-switch.patch:9749aedd8f99 0002-held-fence-calls.patch:9b8185403b41` (both hashes equal `sha256sum patches/*.patch`); `Ran 37 tests`, `OK`; `True`; `calls=['write'] tag_in_content=False`; gate: no `FAIL` line, `patched parser ok (2 patches: …)`, `preflight ok`, `dry-run ok`, `flags ok (3 engine, 15 server: 142 engine flags known)`, five `pack flags ok`, `imports ok (58 serve modules)` | 1 each | the same build carries Plan 22's FFmpeg libraries; step 4 is green since `699f1e6` |
| 2026-12-04 | Row 11. The owner's `./run-qwen4` (pasted), then `docker inspect basalt`, `docker exec basalt … python -B -c '… "held" in CodeTracker._in_code.__code__.co_varnames'`, `docker logs basalt`, and `opencode.db` read-only | paste: `== image: iphands/basalt-blackwell:cu1343-sm120`, `== pack:  /mnt/noir/scratch/ai/llm/models/vllm/jesdga/Qwen4-35B-A3B-NVFP4.basalt (46176601478 bytes, 43 GiB)`, `== mode:  6 slots × up to 400000 (one KV pool), kv=int8, ple-io=ram, vision=dynamic, io=buffered, …`, the command line ends `--max-running 6 --vision dynamic --reasoning-effort xhigh --reasoning-budget-tokens 262144 …`; `[server] cosmo-6000  ctx=400000 kv=int8 ple-io=ram max-running=6 spec=8 temp=1.0 top_p=0.95 top_k=20 vision=gpu0`, `[server] loaded   19.4GiB 15.9s  cuda0=18.9GiB ram=0.5GiB`, `[server] kv       0.5/27.4GiB cuda0 elastic slots=6`, `[server] slots    slots 6 × up to 400000 ctx, others queue`, `[server] weights  loaded, ctx=400000 images=on`, `[server] video    on, FFmpeg 6 (libavformat 60.16.100) from /lib/x86_64-linux-gnu/libavformat.so.60`. Container: image id `1afdf20fb307…` (row 10's), started 2026-12-04T19:52:39Z; the `exec` check prints `True`. Requests: `docker logs` holds 0 ` done ` lines; `opencode.db` holds no part created after the boot | 1 | the boot is on the patched build (Rule A.3). The six slots and `xhigh` are `699f1e6`'s defaults. The `video    on` line is Plan 22's to record. The client turn is still owed |

## Notes / Deviations

- 2026-12-04: gate step 4 was red before this plan touched anything (Evidence row 4), from a file this
  plan does not own. Every gate run of this plan reports step 4 as it finds it and says whether the
  only failures are those two lines.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| A call written inside unclosed thinking is also lost to a miscounted fence | the reasoning state asks `_in_code()` of the thinking's own fences; the patch leaves it | the upstream issue (T4); a later plan if upstream declines |
| The owner files the draft in the plan's appendix with `jesdga95/basalt`, or decides not to | nothing is posted by an agent; upstream's answer decides whether `0002` is dropped, replaced or kept | the owner; T5 records the outcome or the issue's number |
| Drop or re-fit `patches/0002` at each repin | `./build` refuses a patch that does not fit; gate step 2c fails when upstream fixes the leak itself | the repin plan of the day |
