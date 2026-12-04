# Plan 09 — `./qwen4/run` — Tracker

## Overview

- Status: 50% complete (1/2 tasks)
- Start date: 2026-12-03
- Plan: `context/plans/09_qwen4_launcher.md`
- Evidence: the launcher's echoed `docker … serve …` line (T1); boot log and bench rows (T2)

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `09_qwen4_launcher.md`.
2. Environment: the `cu1321-sm120-qwen4` image, built by the owner with `./container/build-qwen4`.
3. Ordering: T1, then T2 (needs the GPU).
4. Commit per task as `[P9][T<n>][<topic>] <summary>`, with this tracker's row in the same commit.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: write the launcher | `qwen4/run` | done | Command line checked with a stub docker. Nothing booted. |
| 2 | T2: boot and bench | — | blocked | Owner step. Booted on both images; the bench is still to do. |

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-03 | `./qwen4/run` with a stub docker, then with the real one and no image | expected `serve` line; then the `docker pull` hint, rc 1 | 1 | no GPU, no image |
| 2026-12-03 | launcher's arguments fed to `vllm-rs frontend` in the `qwen4` image | accepted; an unimplemented control flag is refused | 1 | no engine attached |
| 2026-12-03 | owner boot, Python API server (`docker logs`) | serves; KV cache 2,818,945 tokens (40.22 GiB) | 1 | not benched |
| 2026-12-03 | owner boot on our `cu1321-sm120-qwen4` build, Python API server (`docker logs`) | serves, 4 chat requests returned 200, no errors; KV cache 2,991,387 tokens | 1 | not benched |

## Notes / Deviations

- The default image is our own build since 2026-12-03 (owner request), and `RUST_FRONTEND` defaults to 0 again: our image has no
  Rust API server. Upstream's image is still selectable (`qwen4/run` header).

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Change `IMAGE_TAG` to `cu1321-sm120-main`, delete `container/build-qwen4` | vllm#71659 is not merged | the repin that includes it |
