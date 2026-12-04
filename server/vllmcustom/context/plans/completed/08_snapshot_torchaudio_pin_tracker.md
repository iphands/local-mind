# Plan 08 — Let the main snapshot take torchaudio 2.11.1 / torchvision 0.29.2 — Tracker

## Overview

- Status: 100% complete (2/2 tasks)
- Start date: 2026-12-03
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
| 1 | T1: preflight accepts py3-none wheels | `container/preflight` | done | 0.29.2 accepted, 0.29.9 still refused. |
| 2 | T2: `VLLM_MAIN_TORCHAUDIO_REF` | `container/versions.env`, `container/build` | done | Value unchanged (`v2.11.0`); the repin moves it. |

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-03 | `container/preflight` at vLLM `708fea5`, torchvision 0.29.2 / torchaudio 2.11.1 / flashinfer 0.7.6 | before: MISMATCH, rc 1. After T1: `preflight OK`, rc 0. With 0.29.9: MISMATCH, rc 1 | 1 | pass/fail check |
| 2026-12-03 | pin block of `container/build` alone, with a marker value in `VLLM_MAIN_TORCHAUDIO_REF` | `VLLM_REF=main` takes the marker, a release takes `v2.11.0`, an explicit `TORCHAUDIO_REF=` wins | 1 | gate step 4: `preflight OK` for both sets |

## Notes / Deviations

- Gate step 2 (shellcheck) reports findings that predate this plan, in files it does not touch.
- Step 6 (runtime) did not run. These are build-time pins, and no image was built.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Confirm `torchaudio-build` compiles at 2.11.1 | not built yet | the owner's build after the `708fea5` repin |
