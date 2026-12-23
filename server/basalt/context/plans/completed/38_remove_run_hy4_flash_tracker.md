# Plan 38 — Remove `./run-hy4-flash`; let the gate check launchers whose pack is not on disk — Tracker

## Overview

- Status: 100% complete (2/2 tasks), closed 2026-12-23
- Start date: 2026-12-23
- Plan: `context/plans/completed/38_remove_run_hy4_flash.md`
- Evidence: the table below; gate output in `captures/` (gitignored)

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `38_remove_run_hy4_flash.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2`.
3. Ordering: T1 → T2.
4. Commit per task as `[basalt][P38][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: remove the launcher; stand-in packs in the gate | `run-hy4-flash`, `preload`, `run-*`, `scripts/stand-in-packs`, `RULES.md`, `README.md`, `AGENTS.md` | done | Launcher deleted; the five others refuse a Hy4-flash pack and say no launcher serves it; `./preload` needs a pack named. `scripts/stand-in-packs` writes 4 MiB stand-ins for the three kept launchers whose packs are gone, and gate 4, 5 and 5b use them. Expected count `13 b` → `12 b`. Full gate 1–6 with 2c and 5b: no `FAIL` (Evidence) |
| 2 | T2: harvest and close | `context/`, `SERIES.md`, Plans 11, 12, 17 | done | Plans 11 and 17 → `abandoned/`; Plan 12 T4 `skipped`; `distilled.md` § *A 4 MiB stand-in pack is enough to check a launcher's flags*, the rename table and the Hy4-flash entry; `pitfalls.md`'s two Hy4-flash entries. The `./run-hy4` boots that other open plans still list are no longer owed (`SERIES.md`) |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-23 | `model_plan` in the `14a54d7` image on hand-made packs (header and `meta` only) | sections must be 2 MiB aligned in a file of 64 KiB or more, else `not a .basalt model file (too short)` / `lies outside the file or is misaligned`; then good flags give `gpu 0: CUDA sees 0 of the 1 GPUs chosen`, as the real Muse pack does, and bad ones the engine's own refusal. DeepSeek without `context_length`: `--max-context 400000 is past the model's maximum context of 8192 tokens` | 1 | the ground for the stand-ins |
| 2026-12-23 | T1: the full gate (blocks of RULES.md, the preflight first, the rest side by side; output `captures/gate_2026-12-23_p38-t1.txt`) | `PRODUCT_B=12 AUDIT_B=5 TOTAL_B=17`, `env ok`, `shellcheck ok` ×2, `parser ok (HEAD, 2 patches: …)`, `preflight ok`, `stand-in:` for `run-qwen3.8-flash-next`, `run-inkling2-mini`, `run-deepseek-v4.1-flash`, `dry-run ok`, `flags ok (4 engine, 16 server: 156 engine flags known)`, `pack flags ok` ×9, `imports ok (95 serve modules)`, `server env ok`; no `FAIL` | 1 | image `cu1343-sm120-14a54d7`; 14 s in all |
| 2026-12-23 | T1 controls: 5 with `EXTRA_ARGS=--no-such-flag`; 5b with `--ple-io ram`, `--kv int8`, `--slot-full-context`; 4 with `LOAD_ORDER=plan` | `FAIL(flags) --no-such-flag`; `unknown argument: --ple-io` for Inkling (stand-in), Mistral 5 Nano and Muse (real); `--kv int8: invalid value` for DeepSeek (stand-in); `--slot-full-context` refused for all seven modes that take `EXTRA_ARGS`; `FAIL(dry:load) … not file order by default` for all seven | 1 | |

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
