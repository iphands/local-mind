# Plan 06 — Augmenter base repair — Tracker

## Overview

- Status: 100% complete (5/5 tasks)
- Start date: 2026-12-23
- Plan: `context/plans/completed/06_augmenter_repair.md`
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
| 5 | T5: Before/after replay | tracker | done | Meets the expected observation on both APIs and in passthrough mode. It also exposed a wrong counter, see Notes. |

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-23 | Replay, three-turn conversation, debug build of `7698113`, fake backends | defects reproduced; output in the plan | 1 per API | deterministic |
| 2026-12-23 | Same replay, debug build of the last T4 commit: OpenAI, Anthropic, and OpenAI with `--streaming-mode passthrough` and `stream: true` | 8 requests: 3 side calls (8 before), every request starts with the previous one's messages (`1/1` to `13/13`), all 200 with the side model down, thinking kept on 5 of 5 tool steps; counters 3 calls, 1 failure, 5 reused | 1 per mode, identical output | deterministic |
| 2026-12-23 | Project gate on that commit (`RUSTFLAGS='-D warnings'` form, see pitfalls) | check, clippy, fmt exit 0; 969 lib tests, 991 with `influxdb` | 1 | 982 / 1004 before; the drop is tests of the removed typed path |

## Notes / Deviations

- The review behind this plan listed four defects. The replay showed two more: the previous turn's block vanished when a new user
  message arrived, and Anthropic requests with string `content` paid for a side call whose answer was thrown away.
- T4 first counted a request as reused even when its own side call had failed. The T5 replay read 6 where 5 was right; fixed in a second T4 commit.
- The replay script is not in the repo; the handler test `one_side_call_per_user_message_and_earlier_messages_never_change` covers the same
  conversation on both APIs.
- Not run: the owner's live servers and a real OpenCode session.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| A/B whether the added context improves answers | the repair makes it safe and cheap, not useful | later plan |
| One real session through `just run-two`: `augment_calls_total` should climb once per user message, and `cache=` on the stats line should stay high from step to step | every check here used fake backends | owner, next restart |
| `timeout_secs: 300` in the live `config.run-two.yaml` | a hung side model no longer fails a request, but can hold the first step of each user message for 5 minutes | owner decision |
