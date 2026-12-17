# Plan 30 — DeepSeek-V4.1-Flash launcher: `./run-deepseek` — Tracker

## Overview

- Status: 60% complete (3/5 tasks)
- Start date: 2026-12-16
- Plan: `context/plans/30_deepseek_launcher.md`
- Evidence: this tracker's Evidence table; gate run by the agent on this host (docker reachable), on the tree
  with Plan 29's uncommitted edits (pin `bb70ebe`, image `iphands/basalt-blackwell:cu1343-sm120` = `cu1343-sm120-bb70ebe`)

## Resume Instructions

1. Read `CLAUDE.md`, `context/plans/RULES.md` (in full), then `30_deepseek_launcher.md`.
2. Environment: docker as yourself; `shellcheck` (at `/usr/local/bin` on 2026-12-16, not `~/.local/bin`); `python3`
   with `jinja2`; `/mnt/noir` mounted. The gate blocks write to `/tmp/opencode/`, which did not exist on 2026-12-16:
   run them with that path pointed at a scratch directory.
3. Ordering: T3 (the owner's boot) and T5 (the owner runs `scripts/lock-deepseek-engram` on noir), then T4. Plan 29's edits
   were committed at `7d027e6`.
4. Commit per task as `[basalt][P30][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: `./run-deepseek`, gate checks, README | `run-deepseek`, `RULES.md`, `README.md` | done | Gate 1–6 with 2c and 5b all run and pass (Evidence, 2026-12-16); both negative controls fire. README: this task's hunks only, staged from a diff against HEAD |
| 2 | T2: other launchers point at `./run-deepseek` | `run`, `run-hy4`, `run-ink` | done | `deepseek41` arm in each; gate step 4 checks all three on the synthetic and the real pack; README's three refusal lines. Gate 1–6 with 2c and 5b pass (Evidence). Hunks staged from a diff against HEAD; Plan 29's left in the tree |
| 3 | T3: the owner's boot | tracker | pending | owner |
| 5 | T5: `scripts/lock-deepseek-engram` (noir, root) | `scripts/lock-deepseek-engram` | done | The owner's request, 2026-12-16. Synthetic-pack cases on cosmo and `--help` under noir's Python 3.13 (Evidence). On noir: the owner's run |
| 4 | T4: harvest and close | `context/`, SERIES | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-16 | `DRY_RUN=1 ./run-deepseek` | `== mode:  4 slots × up to 400000 (one KV pool), kv=fp8, ple-io=direct, vision=dynamic, io=buffered, load=file, …`; the NFS note with the `./preload` command; `serve /models/DeepSeek-V4.1-Flash-1214-UD-IQ1_M.basalt … --gpu 0 --max-context 400000 --kv fp8 --ple-io direct --max-running 4 --vision dynamic`; `== (DRY_RUN) nothing started` | 1 | |
| 2026-12-16 | Gate 0–1c | `INTERPRETER bash=5.3.20(1)-release python=3.14.10 at=/usr/bin/python3`; `PRODUCT_B=10 AUDIT_B=5 TOTAL_B=15` (product list includes `run-deepseek`); `2 p`; `CLASSIFIED=17`; `env ok` | 1 | `run-deepseek` staged before the run, so `git ls-files` lists it |
| 2026-12-16 | Gate 2, 2b, 2c, 3 | `shellcheck ok (product)`, `shellcheck ok (audit)`; `parser ok (HEAD, 2 patches: pinned call, patched call, fence tests OK)`; `preflight ok` | 1 | shellcheck 0.11.0 at `/usr/local/bin` |
| 2026-12-16 | Gate 4 | `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`, no `FAIL`; `storage/` existed before | 1 | negative control, `PLE_IO=ram` exported: `FAIL(dry:deepseek) missing: --kv fp8 --ple-io direct`, `FAIL(dry:deepseek-default)` ×2 |
| 2026-12-16 | Gate 5, 5b, 6 | `flags ok (4 engine, 15 server: 150 engine flags known)`; six `pack flags ok` lines, the new one `./run-deepseek: the model of the pack takes --max-context 400000 --kv fp8 --ple-io direct --max-running 4; no card, no plan`; `imports ok (86 serve modules)`, `server env ok (the versions uv.lock pins)` | 1 | negative control, `EXTRA_ARGS='--kv int8'` over 5b: `FAIL(pack-flags) ./run-deepseek: --kv int8: invalid value; accepted: fp8 (default), fp16` |

| 2026-12-16 | The Pre-Identified commands, after T2: `DRY_RUN=1 ./<l> <the DeepSeek pack>` for `run`, `run-hy4`, `run-ink`, `run-qwen4` | each `rc=1`, last line `##   serve it with ./run-deepseek instead.` | 1 | before T2: `./run` printed a docker command with `--kv int8 --ple-io ram` (plan § Pre-Identified) |
| 2026-12-16 | Gate 0–6 with 2c and 5b after T2 | `PRODUCT_B=10`, `env ok`, both `shellcheck ok`, `parser ok (HEAD, 2 patches: …)`, `preflight ok`, `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)` (no `FAIL(dry:deepseek-pointer)`), `flags ok (4 engine, 15 server: …)`, six `pack flags ok`, `imports ok (86 serve modules)`, `server env ok` | 1 | no separate negative control for the pointer loop: the pre-T2 output above is the case it would catch |
| 2026-12-16 | T3 evidence, the owner's first `./run-deepseek` boot on `cu1343-sm120-bb70ebe` (`storage/cache/basalt/1e03dabdc1b526c5/engine.log`) | homes `main card 224, RAM 160, file 0` of 384; RAM tier 51.3 GiB loaded in 254.7 s; prompts: 467 tok at 19.2 tok/s then 86 at 0.7 tok/s; 9874 tok at 37.1 tok/s; a 9925-tok turn reusing 9915: 182 generated at 32.6 tok/s. `prefill chunk` lines: engram io 21094 of 22109 ms (466 tok), 105947 of 107288 ms (4096 tok) | 1 | Engram rows from NFS are 94–99 % of prefill; no watchdog stop. T3 stays open (no reply quoted yet) |
| 2026-12-16 | `BUFFERED_IO=0 SAMPLES=300 ./preload --check <the NFS pack>` (skips cosmo's cache); noir over `ssh helper@noir.lan`: `free -g`, `findmnt`, `ulimit -l` | `29.0 ms each: COLD`. noir: Debian 13, btrfs `/main` (zstd:3), 188 GiB, 167 available; no vmtouch, no sudo, memlock 8192 KiB for `helper` | 1 | `fincore`/`mincore` as `helper` report every page cached (226 GiB of a 188 GiB host): the kernel lies to a caller that cannot write the file |
| 2026-12-16 | T5: `--dry-run` on the NFS pack; a 40 MiB synthetic pack: lock, SIGTERM, replace, `ulimit -Sl 1024 -Hl 1024`, short file, non-pack, `--section nosuch`; `--print-unit`; `ssh helper@noir.lan 'python3 -I - --help'` | `section engram: offset 148383989760, 110595290400 bytes (103.0 GiB)`, refused on cosmo (MemAvailable 61.7 GiB); `VmLck: 40960 kB`; SIGTERM rc 0 in 15 ms; replaced rc 3; `cannot raise RLIMIT_MEMLOCK … run as root` rc 1; incomplete, non-pack, unknown section rc 1 each; noir's Python 3.13 prints the usage | 1 | not run: the lock on noir (root, the owner's). The full gate ran at `7d027e6` before the script was tracked; it is Python, outside the bash product set |

## Notes / Deviations

- 2026-12-16: `RULES.md` § *Project gate* → Prerequisites still says shellcheck is at `~/.local/bin`; on this date it is
  only at `/usr/local/bin` (0.11.0). Not changed here; recorded for T4's harvest.
- The gate's `/tmp/opencode/` scratch path is missing in a Claude Code session; the blocks ran with it pointed at a
  session scratch directory. Same note for T4.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| RTX 4060 as a peer card (`--gpu 0,1 --gpu-mode peer`) | The 1214 card's tip; needs a `-DPEER_ADA=ON` image and GPU 1 in the container | a later plan (Dockerfile) |
| Tune `--spec`, `--draft-experts`, `PARALLEL` on this card | Defaults are upstream's and unmeasured | Plan 05 or a later plan |
