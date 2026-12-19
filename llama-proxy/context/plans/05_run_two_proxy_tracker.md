<!-- hands-plan:v1 2026-10-16 -->
# Plan 05 — `just run-two`: one proxy, two backends — Tracker

## Overview

- Status: 100% of tasks (5/5 tasks)
- Start date: 2026-12-19
- Plan: `context/plans/05_run_two_proxy.md`
- Evidence: the table below; live servers are basalt's `./run-two` on `cosmo.lan`

## Resume Instructions

1. Read `CLAUDE.md`, `context/plans/RULES.md` (in full), then `05_run_two_proxy.md`.
2. Environment: `server/basalt/run-two` up (`:8700` and `:8710`). Never stop the owner's proxy on `:8799`; test on a spare port with no exporter.
3. Ordering: T1 to T5 in order. T3 before T4: the pin needs the model and its `high` variant declared.
4. Commit per task as `[proxy][P5][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: The two-backend config | `config.run-two.yaml.default`, `.gitignore` | done | `check-config` valid and `test-backend` 4/4 probes on the template and the live file. Live file made from `config.yaml` (backend section only), mode 600, ignored before it was created. The old commented-out backends were not copied into it; they are still in `config.yaml`. |
| 2 | T2: The recipe | `justfile`, `README.md` | done | `just --dry-run run-two` prints the `runstream` command plus `--config config.run-two.yaml`; `runstream` prints as before. |
| 3 | T3: The `cosmo-alt` model | `opencode.jsonc` | done | `bin/model-switcher status` lists `cosmo-proxy/cosmo-alt` at 400,000 / 368,000 / 262,144 with image input, the same as `cosmo-proxy`. |
| 4 | T4: Pin the reviewers | `neckbeard.md`, `hoodie.md`, root `README.md` | done | `bin/model-switcher status`: both reviewers on `cosmo-proxy/cosmo-alt#high`; `local-mind`, `chat` and the default on `cosmo-proxy/cosmo-proxy`. |
| 5 | T5: Live routing and reasoning check | tracker | done | Confirmed on every combination; see Evidence. The plan stays open for the owner check in Follow-ups. |

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-19 | Project gate at `43c51b8`, before any change | check, clippy, fmt exit 0; 982 lib tests pass, 1004 with `influxdb` | 1 | |
| 2026-12-19 | Routing, live servers: debug build of `f2ea9d1` (no Rust change in this plan), `--streaming-mode passthrough`, template config on a spare port; `cosmo-proxy`, `cosmo-alt`, `cosmo-light`, each streaming and not | answered by `cosmo-6000` / `cosmo-6000-qwen4` / `cosmo-6000-qwen4` | 1 each, 6 requests | pass/fail, from the `model` field of the reply |
| 2026-12-19 | Same six requests, single-backend config (the live `backend:` values of `config.yaml`) | all answered by `cosmo-6000` | 1 each, 6 requests | |
| 2026-12-19 | Reasoning: the template config pointed at two local capture servers; effort `high` and effort absent, two aliases, streaming and not | `high` arrived as `high`; absent stayed absent; the only changes were `model`, and `stream_options.include_usage` on streams | 1 each, 8 requests | that `stream_options` injection is existing passthrough behavior |
| 2026-12-19 | Project gate after the T2-T4 edits | check, clippy, fmt exit 0; 982 / 1004 lib tests pass | 1 | |

## Notes / Deviations

- The spare-port runs used configs without the InfluxDB exporter, so no test sample reached the owner's bucket. The live
  `config.yaml` and `config.run-two.yaml` were therefore not run themselves; the second passed `check-config` and `test-backend`.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| One real neckbeard/hoodie review through `just run-two`, after the owner restarts the proxy and opencode | The checks here used curl-style requests, not opencode | Plan 05, before its close |
