# Plan 08 — Let the main snapshot take torchaudio 2.11.1 / torchvision 0.29.2 — Tracker

## Overview

- Status: 0% complete (0/2 tasks)
- Start date: — (set when T1 starts)
- Plan: `context/plans/08_snapshot_torchaudio_pin.md`
- Evidence: preflight output, pasted below. No image, no GPU.

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `08_snapshot_torchaudio_pin.md`.
2. Environment: the four `$BUILD_DIR/src` trees, with vLLM `708fea5` fetched.
3. Ordering: T1, T2, then the repin itself by `repin.md` (outside this plan).
4. Commit per task as `[P8][T<n>][<topic>] <summary>`, with this tracker's row in the same commit.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: preflight accepts py3-none wheels | `container/preflight` | pending | |
| 2 | T2: `VLLM_MAIN_TORCHAUDIO_REF` | `container/versions.env`, `container/build` | pending | |

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|

## Notes / Deviations

- Gate step 2 (shellcheck) reports findings that predate this plan, in files it does not touch.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
