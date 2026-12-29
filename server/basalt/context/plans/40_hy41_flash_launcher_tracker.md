# Plan 40 — Hy4.1-flash launcher: `./run-hy4.1-flash` — Tracker

## Overview

- Status: 25% complete (1/4 tasks)
- Start date: 2026-12-28
- Plan: `context/plans/40_hy41_flash_launcher.md`
- Evidence: the table below; logs in `captures/` (gitignored). Test environment: host `cosmo`, RTX PRO 6000 (GPU 0).

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `40_hy41_flash_launcher.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2`; the gate's `/tmp/opencode` pointed at a directory that exists.
3. Ordering: Plan 39 T1 first (the image), then T1 → T2 → T3; T4 (a revision) came after T1 and shares T2's boot. T1 also needs the whole pack on disk.
4. Commit per task as `[basalt][P40][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.
5. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: the launcher, the pointers, the gate | `run-hy4.1-flash`, `run-*`, `RULES.md`, `README.md`, `AGENTS.md` | done | Gate and control pass on the real pack |
| 2 | T2: owner boot | tracker Evidence | pending | |
| 3 | T3: harvest and close | `context/`, `SERIES.md` | pending | |
| 4 | T4 (revision): `KV=fp8`, `VRAM_RESERVE_MIB=2560` by default | `run-hy4.1-flash`, `README.md`, `RULES.md` step 4 | in-progress | In the launcher, gate passes; owed: an owner boot that reads a picture beside a long conversation |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-28 | Gate 1, 2, 2b, 2c and 4 with the launcher in the tree, the download at about 20% and no image yet | `PRODUCT_B=13`, `shellcheck ok` ×2, `parser ok`; step 4 fails only for the launcher's default pack, which it refuses as incomplete | 1 | stand-in packs pass every other check of it |
| 2026-12-28 | The whole pack on disk; gate 1–6 with 2c and 5b on `cu1343-sm120-d73479e` | 158,758,767,345 bytes, as its header says; no `FAIL`; `pack flags ok (./run-hy4.1-flash: … --max-context 400000 --kv fp16 --ple-io ram --max-running 4; no card, no plan)` | 1 | `captures/gate_2026-12-28_p39-p40-t1.txt`; only comments and `README.md` changed after it, and steps 1, 2 and 4 were run again |
| 2026-12-28 | Control: `EXTRA_ARGS='--kv k8v4'`, step 5b | `FAIL(pack-flags) ./run-hy4.1-flash: --kv k8v4: invalid value; accepted: fp16 (default), fp8, int8 (experimental), nvfp4 (experimental), f32` | 1 | fails, as it must |
| 2026-12-28 | Reckoned: Hy4.1-flash with the card to itself, and beside `sd-server-6000` | 87.1 GiB before context, 7.0 free; beside it 81% of the experts on the card at 400000 `int8`, 85% at 32000 | – | an estimate from the 2026-11-20 boot's 6395 MiB free, less 0.8 GiB for the smaller drafter; T2 checks it |
| 2026-12-28 | Before T4: the owner's boot of 2026-12-29T01:17:34Z (`fp16`, no reserve flag); agent, read-only: `docker logs basalt`, `engine.log`, `nvidia-smi` | `VRAM reserve: 512 MiB (the model's default)`; `main card 512`, RAM 0; 87392 MiB free as the tier opened, 7537 with everything loaded; conversations past 311,000 tokens (298,645 took 4382 MiB); 65 images read, then `no device memory for the image encoder (1213 MiB)`, 847 MiB free soon after | 1 | the "before" T4 was chosen on; not written up as T2 |
| 2026-12-28 | T4: gate 1–6 with 2c and 5b on `cu1343-sm120-d73479e` | no `FAIL`; `pack flags ok (./run-hy4.1-flash: … --kv fp8 --ple-io ram --vram-reserve-mib 2560 --max-running 4; no card, no plan)` | 1 | `captures/gate_2026-12-28_p40-t4.txt`; only this tracker changed after it |
| 2026-12-28 | T4 controls: `EXTRA_ARGS='--kv k8v4'` in step 5b; `VRAM_RESERVE_MIB=2g` | `FAIL(pack-flags) ./run-hy4.1-flash: --kv k8v4: invalid value`; the launcher refuses `2g` by name | 1 | both fail, as they must |

## Notes / Deviations

- 2026-12-28: the pack's SHA-256 was still being computed at this commit.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `context/pitfalls.md` still says Hy4-flash refuses `--ple-io ram` | true at `ad274aa`; the engine has taken it since v0.6.0 | T3 |
