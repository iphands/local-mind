# Plan 26 — Repin Basalt to v0.7.1 (`7f065b4`) and rebuild the image — Tracker

## Overview

- Status: 33% complete (1/3 tasks)
- Start date: 2026-12-07
- Plan: `context/plans/26_basalt_repin_v071.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Test environment: host `cosmo`,
  RTX PRO 6000 (GPU 0), packs on NFS and in `models.local/`.

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `26_basalt_repin_v071.md`.
2. Environment: docker as yourself (the agent's session was in the `docker` group on 2026-12-07: `id` lists
   `995(docker)`); `shellcheck`; `python3` with `jinja2` (gate step 2c); `/mnt/noir` mounted; the gate's
   scratch paths pointed at a directory that exists.
3. Ordering: T1 → T2 → T3. **T1's `versions.env` edit stays uncommitted until the owner's `./build` has made
   the image**: gate steps 5, 5b and 6 need one.
4. Commit per task as `[basalt][P26][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.
5. Rule P1: other writers are live here (Plan 25 is in progress in the same tree). Stage explicit paths;
   re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to `7f065b4`, owner build, gate on the new image | `versions.env`, `README.md` | done | Pin `7f065b4` (Evidence row 1). The owner's `./build` (2026-12-07 18:26 PST) made `1e7dd216ad92` = `cu1343-sm120-7f065b4` = `cu1343-sm120` = `latest`, labels `ai.basalt.ref=7f065b40…`, `ai.basalt.patches=0001-…:9749aedd8f99 0003-load-in-file-order.patch:6b554c665eb3`; both patches applied with offsets only on `0001`, no fuzz; `basalt --version` → `v0.7.1` (Evidence row 3). Gate 1–6 with 5b pass on it, no `FAIL`; step 5's control fires (Evidence rows 4–5). `README.md`: Status, Pins, Build, the patch list, `./publish`'s tag. |
| 2 | T2: owner boots on the new image | tracker Evidence | in-progress | One of four recorded. `./run-qwen4` has served on `1e7dd216ad92` (engine `v0.7.1`) since 2026-12-07 18:27 PST, four starts; the one read here (2026-12-10 11:31 PST, still up on 2026-12-12) loaded with no error and ended 1,200 of 1,205 requests `end=stop` (3 cancelled by the client, 2 refused as longer than the context) (Evidence row 6). `./run`, `./run-ink` and `./run-hy4` have not booted on this image: their newest engine logs end before its build. Plan 28 moves the pin to v0.7.3 on 2026-12-12, so they are recorded only if the owner boots this image again (`IMAGE_OVERRIDE`), else `skipped` at T3. |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-07 | T1 agent half, before the build: `git fetch --tags origin` in `vendor/basalt`; `patch -p1 --fuzz=0 --dry-run` of both patches on an export of `v0.7.1`; gate step 2c with `GATE_2C_REV=v0.7.1`; a `git grep -F` of every launcher flag at both pins; `PREFLIGHT_ONLY=1 ./build` | `v0.7.1` → `7f065b4`, 133 commits on. `0001`: hunks 2–4 at offsets +1, +26, +26. `0003`: clean. `parser ok (v0.7.1, 2 patches: pinned call, patched call, fence tests OK)`. Flags: all present at both pins. `== vendor/basalt at 7f065b4…, clean`, `== patch fits:` for both, `Check complete, no warnings found.`, `preflight ok`, tag `cu1343-sm120-7f065b4` | 1 | the plan's Key Facts |
| 2026-12-07 | The Qwen4 pack on noir against the model card: `ls -l --time-style=full-iso`, `sha256sum` (18.1 s); the card read at `huggingface.co/jesdga/Qwen4-35B-A3B-Basalt` (README and commit list) | `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Qwen4-35B-A3B-NVFP4.basalt`, 34,384,266,513 bytes, modified 2026-12-07 18:17:23 PST, sha256 `09bc931b1a7b8e2544fcc2b9d8c567f72e778fd4b4cbad0d7c21f7a74e3d07c0`, the card's (HF `9d50f2f`, "Pack with Qwen's updated MTP weights (2026-12-07)", after `ff5ac56`, 0.7.1's re-rounded n-gram table). The `.bak` beside it is 2026-12-06 10:55 PST, same size. The card: "Needs Basalt 0.7.0 or later"; "every other tensor is unchanged from the previous file"; "DFlash 2 and greedy output are unchanged" | 1 | the owner already has the newest pack: no re-download or `--splice` is needed |
| 2026-12-07 | T1 after the owner's `./build` (log `captures/build_2026-12-07_7f065b4.log`, 741 lines): `docker image inspect`; the log's patch lines; `docker run --rm --network none --entrypoint /opt/basalt/bin/basalt <image> --version` | `1e7dd216ad92`, 3,795,089,827 bytes, created 18:26:20 PST; tags `cu1343-sm120-7f065b4`, `cu1343-sm120`, `latest`. Log lines 47–56: `== applying 0001-buffered-io-switch.patch`, three files, hunks 2–4 at offsets 1, 26, 26; `== applying 0003-load-in-file-order.patch`, two files, no offset; no `FAILED`. `[544/551] Linking CXX static library libmodels.a`, `[546/551] Linking CXX executable /opt/basalt/bin/basalt`. `--version` → `v0.7.1` | 1 | v0.7.0's image (`8d51390125eb`, same patches) is 3.8 GB too |
| 2026-12-07 | T1: project gate 1–6 with 5b on that image (the blocks of `RULES.md` § *Project gate*, run in order from the project root, on this commit's tree) | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=9 AUDIT_B=5 TOTAL_B=14`; `env ok`; both `shellcheck ok`; `parser ok (HEAD, 2 patches: pinned call, patched call, fence tests OK)`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 15 server: 144 engine flags known)`; five `pack flags ok`: `--max-running 3`, `1`, `1`, `4`, `6` for `./run`, `--single`, `./run-hy4`, `./run-ink`, `./run-qwen4`; `imports ok (58 serve modules)`; no `FAIL`; exit 0 | 1 | 144 engine flags against 143 at v0.7.0 (Plan 24): `--conversation-cache-eviction` |
| 2026-12-07 | T1 control: step 5 with `EXTRA_ARGS=--no-such-flag` | `FAIL(flags) --no-such-flag` | 1 | fires |
| 2026-12-12 | T2, read-only at 16:20 PST from the owner's running container: `docker inspect basalt`, `docker logs basalt` (4,907 lines), `docker exec basalt /opt/basalt/bin/basalt --version`, the engine log `storage/cache/basalt/2b6e2668d86e1b56/engine.log`, the other packs' engine logs' last lines. The agent sent no request | image `sha256:1e7dd216ad92…` (`cu1343-sm120`), started 2026-12-10T19:31:37Z, running; `--version` → `v0.7.1`. Command: `serve /models/Qwen4-35B-A3B-NVFP4.basalt … --max-context 400000 --kv fp16 --ple-io ram --max-running 6 --vision dynamic --reasoning-effort xhigh --reasoning-budget-tokens 262144 --drafter mtp … --drafter mtp`; env `BASALT_BUFFERED_IO=1`, `BASALT_LOAD_ORDER=file`. Start: `placed n-gram table 10.7GiB 22.8s`, `loaded 19.9GiB 75.3s cuda0=19.4GiB ram=0.5GiB`, `every expert is resident`, `kv 1.3/50.2GiB cuda0 elastic slots=6`, `slots 6 × up to 400000 ctx`, `video on, FFmpeg 6`. Engine log: `BASALT_LOAD_ORDER=file: each load reads its files once, in file order`, `file order: 21926 reads, 36.75 GiB from 1 file(s), 8 threads`; `load: weights` 0 at 19:32:05Z → 21,344,690,688 at 19:32:53Z. Requests: 1,205 `done` lines: 1,200 `end=stop`, 3 `end=cancelled`, 2 `end=error` (`request exceeds the context window: prompt (408078 tokens) …`, and 409,967); largest prompt served 391,476 tokens. Decode of the 1,025 replies of 200 tokens or more: 84.0 / 520.9 / 967.1 tok/s (min / median / max); drafts accepted 40 / 69 / 100 %. The engine log holds four starts on this image: 2026-12-08 02:27, 20:41 and 21:51 UTC, and this one; each has the `file order:` line and `mtp: draft layer loaded`. Other packs' engine logs, by `ls -l`: the Q6_K_XL one was last written 2026-12-07 18:08 PST (this image was built at 18:26), Inkling's 2026-12-03, Hy4-flash's 2026-11-20 | 1 | `--kv fp16` and the second `--drafter mtp` are the owner's (the launcher's default is `--kv int8`). The weight pass is 21.3 GB in 48 s, about 445 MB/s from NFS in file order with 8 readers: `patches/0003` on a real boot, on the Qwen4 pack, not the Q6_K_XL pack Plan 25 T5 asks for. Not seen: tool calls (the server log does not show them) |

## Notes / Deviations

- None yet.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| A/B `--drafter mtp` against the default DFlash 2 in `./run-qwen4` | The card (RTX 5090, `--kv int8 --ple-io ram`, one request): DFlash 2 469 / 1,060 / 346 tok/s (conversation / structured / prose), MTP 433 / 593 / 385 with the old weights; the updated MTP weights, in a separate A B B A run, 460 → 529, 636 → 1,052, 399 → 437. The two runs are not one comparison, so whether MTP now wins on conversation and prose is unmeasured | Plan 05 (tuning), or a plan of its own if wanted |
