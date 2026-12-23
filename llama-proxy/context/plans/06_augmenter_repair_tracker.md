# Plan 06 — Augmenter base repair — Tracker

## Overview

- Status: 80% complete (4/5 tasks)
- Start date: 2026-12-23
- Plan: `context/plans/06_augmenter_repair.md`
- Evidence: the table below; local fake backends only, no live server

## Resume Instructions

1. Read `CLAUDE.md`, `context/plans/RULES.md` (in full), then `06_augmenter_repair.md`.
2. Environment: none. Tests and the replay use fake backends on loopback. Never stop the owner's proxy on `:8799`.
3. Ordering: T1 to T5 in order.
4. Commit per task as `[proxy][P6][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: Fail open | `src/proxy/handler.rs` | done | A dead side model now gives a WARN and the main backend's 200; the old test asserted the 502 and was replaced. |
| 2 | T2: Raw-JSON injection | `src/augment.rs`, `src/proxy/handler.rs` | done | One path for both APIs. Removed the typed shim, `inject_into_anthropic`, the string-`stop` rewrite and their tests; a body the typed parse refused (numeric `model`, string Anthropic `content`) is now augmented instead of paying for a discarded answer. |
| 3 | T3: Once per user message | `src/augment.rs`, `src/proxy/handler.rs` | done | Handler tests on both APIs: five requests over two turns make two side calls and no earlier message changes. A failure is remembered too, so a turn never gains a block halfway. 2,048 turns are kept. |
| 4 | T4: Counters and docs | `src/augment.rs`, `src/proxy/handler.rs`, `README.md` | done | Three counters, each checked against a distinct value on the rendered page. |
| 5 | T5: Before/after replay | tracker | pending | |

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-23 | Replay, three-turn conversation, debug build of `7698113`, fake backends | defects reproduced; output in the plan | 1 per API | deterministic |

## Notes / Deviations

None yet.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| A/B whether the added context improves answers | the repair makes it safe and cheap, not useful | later plan |
