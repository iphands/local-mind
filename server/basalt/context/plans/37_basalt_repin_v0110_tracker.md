# Plan 37 — Repin Basalt to v0.11.0 (`14a54d7`) and rebuild the image — Tracker

## Overview

- Status: 67% complete (2/3 tasks)
- Start date: 2026-12-22
- Plan: `context/plans/37_basalt_repin_v0110.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Test environment: host `cosmo` (Gentoo, CUDA 13.4 at
  `/opt/cuda`), RTX PRO 6000 (GPU 0).

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `37_basalt_repin_v0110.md`.
2. Environment: docker as yourself (the agent's session is in the `docker` group); `shellcheck`; `python3` with `jinja2`;
   the gate's `/tmp/opencode` scratch path pointed at a directory that exists.
3. Ordering: T1 → T2 → T3. T1's edits are committed and its image is built; T1 and T2 are done since Plan 38 T1 made the gate pass; T3 is next. First thing on resume: `git status --short .`, `docker images iphands/basalt-blackwell | grep 14a54d7`,
   `ls captures/ | grep 14a54d7`, `docker ps`, `pgrep -af 'docker build'` — the owner builds and boots without saying so.
4. **The owner's commands** (from the project root):
   ```bash
   ./build                    # its log: captures/build_<date>_14a54d7.log
   ./publish                  # if wanted
   docker stop basalt basalt-qwen4
   ./run-two                  # or the launcher wanted
   ```
5. Commit per task as `[basalt][P37][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.
6. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Open Unknowns

- None blocking.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to v0.11.0, owner build, gate on the new image | `versions.env`, `README.md` | done | Pin and README; image `f43627149d53` built. Committed with gate 4 and 5b red for four absent packs; both pass since Plan 38 T1 (2026-12-23), three launchers on stand-in packs and `./run-hy4-flash` removed (Evidence) |
| 2 | T2: owner boot on the new image | tracker Evidence | done | `./run-two` boot observed and recorded (Evidence): both load, 733 of 734 requests `end=stop` |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-22 | Both patches on a `git archive` export of `14a54d7`: `patch -p1 --fuzz=0 --dry-run`, then applied; `git diff` of the build inputs, flag table, `serve/config.py` and `loader.cpp` from `313e289`; `docs/changelog/0.11.0.md` read | both apply; `0001` clean, `0003` with offsets only (37–62 lines), no fuzz. The rest is the plan's Key Facts | 1 | patch hashes unchanged: `c5b322e36862`, `52c59f2526ea` |
| 2026-12-22 | With the pin in the tree: `PREFLIGHT_ONLY=1 ./build`; `GPU=none scripts/loader-test` | `Check complete, no warnings found.`, `preflight ok`; `0 warning lines`, `loader_test: no CUDA device, the device cases are not run`, `loader_test: ok`, `== exit:   0` | 1 | host cases only |
| 2026-12-22 | Gate 0–6 with 2c and 5b on the tree with T1's edits (bash blocks of RULES.md § *Project gate* extracted, `/tmp/opencode` pointed at the session scratch; the preflight first, the other blocks side by side) | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=13 AUDIT_B=5 TOTAL_B=18`; `env ok`; `shellcheck ok (product)`, `shellcheck ok (audit)`; `parser ok (HEAD, 2 patches: pinned call, patched call, fence tests OK)`; `preflight ok`; `dry-run ok (image: stub:none)`; 5, 5b, 6: `FAIL(…) no image for BASALT_SHA — run ./build` | 1 | 5/5b/6 fail for want of the owner's image, as expected |
| 2026-12-23 | T1 after the owner's `./build` (log `captures/build_2026-12-22_14a54d7.log`, image created 22:38:52 -08:00): `docker image inspect` labels; the log's patch and venv lines; `--version`; the full gate (output: `captures/gate_2026-12-23_p37-t1.txt`); step 5 with `EXTRA_ARGS=--no-such-flag`, 5b with `EXTRA_ARGS='--ple-io disk'` | image `f43627149d53`, `ai.basalt.ref` `14a54d72362ff3c92d15acc19fd3054cf20bc3b6`, `ai.basalt.patches` `0001-buffered-io-switch.patch:c5b322e36862 0003-load-in-file-order.patch:52c59f2526ea`; `0003` with offsets only (37–62 lines); `== .venv holds what uv.lock pins`; `v0.11.0`. `env ok`, `shellcheck ok` ×2, `parser ok (HEAD, 2 patches: …)`, `preflight ok`, `flags ok (4 engine, 16 server: 156 engine flags known)`, `imports ok (95 serve modules)`, `server env ok (the versions uv.lock pins)`. **5b: `pack flags ok` for 5 of 10 modes** (Qwen4, Mistral 5 Nano, Muse, both halves of `./run-two`), `FAIL(pack-flags) … no pack or serve line in its dry run` for the other 5. **4: `FAIL(dry:…)` lines** (its closing `dry-run ok` line prints regardless). Controls: `FAIL(flags) --no-such-flag`; `FAIL(pack-flags) ./run-muse-glimmer1.5-30b: unknown argument: --ple-io` | 1 | `pack not found` from `./run-qwen3.8-flash-next`, `./run-hy4-flash`, `./run-inkling2-mini`, `./run-deepseek-v4.1-flash` |
| 2026-12-23 | Control for the 4 and 5b failures: both steps on a `git archive` export of `60646c9` (pin `313e289`), beside the same steps on this tree; `ls` of the pack directories | step 4: 101 `FAIL` lines on each pin, 5b: 5 on each, `diff` of the `FAIL` lines empty for both | 1 | not the pin. The NFS pack directory (changed 2026-12-22 22:53 -08:00) holds only Mistral 5 Nano, Muse and Qwen4; `models.local/` is empty (changed 2026-12-23 10:56 -08:00) |
| 2026-12-23 | T2, read-only from the owner's `./run-two` containers (`basalt` started 06:39:29 UTC, `basalt-qwen4` 06:39:39, both image `f43627149d53`, no restarts): `docker inspect`, `docker logs`, both engine logs; read at 18:58 UTC | both with `BASALT_BUFFERED_IO=1` and `BASALT_LOAD_ORDER=file`. Muse: `using OS page cache (103.9 GiB available covers 16.3 GiB read + 0.0 GiB host)`, `file order: 1574 reads, 16.33 GiB`, `loaded 16.3GiB 4.1s`; 351 requests, all `end=stop`, median decode 206 tok/s, largest prompt 335,273 tokens. Qwen4: `file order: 12373 reads, 30.61 GiB`, `loaded 47.5GiB 8.8s`; 382 `end=stop`, 1 `end=cancelled`, median decode 579 tok/s, largest prompt 288,520 | 1 | Qwen4's file-order line was 22613 reads, 47.48 GiB on `313e289`; why it is smaller was not looked into (T3). Decode rates are not comparable with Plan 36's: the traffic differs |
| 2026-12-23 | The full gate on this pin after Plan 38 T1 (`captures/gate_2026-12-23_p38-t1.txt`) | 1–6 with 2c and 5b, no `FAIL`: `flags ok`, `pack flags ok` ×9; Flash-Next, Inkling 2 Mini and DeepSeek on stand-in packs; the controls of 4, 5 and 5b fail | 1 | the plan's "ten launcher modes" are nine without `./run-hy4-flash` |

## Notes / Deviations

- T1 was committed with gate 4 and 5b red (2026-12-23); Rule B item 5 asks for a full pass. *Corrected the same day:* this line said
  "at the owner's request"; the owner had asked for the commits, not for a red gate. The flags are since checked on stand-in packs
  (Plan 38); no real Flash-Next, Inkling 2 Mini or DeepSeek-V4.1-Flash pack has met this image.
- Plan 36 T3 (harvest and close) is still open; its boot evidence was recorded before this pin moved.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| ~~Gate 4 and 5b fail while the default packs of four launchers are absent~~ | RESOLVED: the owner removed the packs, `./run-hy4-flash` went, the other launchers stay | Plan 38 T1 |
| `scripts/loader-test`'s card cases | not run on the card since Plan 29's image | the owner's run with the GPU free |
