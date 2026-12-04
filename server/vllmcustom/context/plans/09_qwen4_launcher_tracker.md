# Plan 09 — `./qwen4/run` — Tracker

## Overview

- Status: 0% complete (0/2 tasks)
- Start date: 2026-12-03
- Plan: `context/plans/09_qwen4_launcher.md`
- Evidence: the launcher's echoed `docker … serve …` line (T1); boot log and bench rows (T2)

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `09_qwen4_launcher.md`.
2. Environment: the `vllm/vllm-openai:qwen4` image, pulled by the owner.
3. Ordering: T1, then T2 (needs the GPU).
4. Commit per task as `[P9][T<n>][<topic>] <summary>`, with this tracker's row in the same commit.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: write the launcher | `qwen4/run` | pending | |
| 2 | T2: boot and bench | — | blocked | Owner step: needs the image pulled and the GPU. |

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|

## Notes / Deviations

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| Switch to our own image | vllm#71659 is not merged | the repin that includes it |
