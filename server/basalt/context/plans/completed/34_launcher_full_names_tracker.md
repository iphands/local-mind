# Plan 34 — Rename the launchers to the models' full names — Tracker

## Overview

- Status: 100% complete (2/2 tasks)
- Start date: 2026-12-19
- Plan: `context/plans/34_launcher_full_names.md`
- Evidence: this tracker; the before/after captures and gate output in the agent's scratch and `captures/` (gitignored)

## Resume Instructions

1. Read `CLAUDE.md`, `context/plans/RULES.md` (in full), then `34_launcher_full_names.md`.
2. Environment: docker as yourself; `shellcheck`; `python3`; `/mnt/noir` mounted; the gate's `/tmp/opencode` pointed at a scratch directory.
3. Ordering: T1 → T2. T1 is one commit: the gate cannot pass half-renamed.
4. Commit per task as `[basalt][P34][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**. Never push.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: rename, rewrite the live references, gate | launchers, `RULES.md`, README, agent files | done | Seven `git mv`s; 41 before/after captures equal with the names mapped back, the 15 docker commands byte for byte; no old name in an in-scope file; gate 1–6 with 2c and 5b pass; both controls fire (Evidence) |
| 2 | T2: harvest and close | `context/`, SERIES | done | `distilled.md`: the name map (§ *The launchers carry the models' full names from Plan 34*); `pitfalls.md`: the `CLAUDE.md` symlink entry and its index row; `high_level.md`: the defaults line dated. Re-read after writing. Plan and tracker moved to `completed/` |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-19 | Before any edit, at `7830dc7`: `DRY_RUN=1` of `./run`, `./run --single`, `./run-qwen4`, `./run-qwen4 --single`, `./run-hy4`, `./run-ink`, `./run-deepseek`, `./run-m5`, `./run-m5 --single`, `./run-muse`, `./run-muse --single`; `--help` of the six; the six non-wrapper launchers on four real packs (Muse, Mistral, DeepSeek, Inkling) | 41 captures; every default dry run rc 0 | 1 | the T1 diff's baseline |
| 2026-12-19 | T1: `git mv` ×7; the rewrite (`run-(qwen4\|hy4\|ink\|deepseek\|m5\|muse)` not inside a longer word, and `./run` not followed by `-` or a word character) over the in-scope files; by hand `exec "$HERE/run"` in `run-qwen4-35b-a3b`, 1b's identity list, step 2's comment, step 4's v0.6.2 slots loop, 1b's count prose; `CLAUDE.md`'s "`./run` boots" (meant every launcher: now "the launchers' (`./run-*`) boots"); the resume commands of the Plan 28, 29, 31 trackers | rewrites per file (suffixed / bare `./run`): launchers 4–17 / 2–12, `lib/common.sh` 2/1, `preload` 2/0, `publish` 0/1, `Dockerfile` 0/1, `scripts/lock-deepseek-engram` 1/0, `README.md` 77/28, `AGENTS.md` 2/2 (`CLAUDE.md` is a symlink to it, `120000` in the index), `RULES.md` 165/46. After: 0 old suffixed names and 0 bare `./run` in those files; `shellcheck -x` clean on the seven | 1 | Plan 16's tracker names `run-hy4`, `run-ink` in a file list of its own history: left |
| 2026-12-19 | T1: the 41 captures again under the new names (`DRY_RUN=1` of the seven and four `--single`s, `--help` of six, the six non-wrappers on four real packs); each diffed against its before-capture after mapping the new names back; the `docker run` lines compared without mapping | 41 of 41 equal after mapping; 15 docker command lines, 0 differ byte for byte | 1 | messages that name a launcher are the only change |
| 2026-12-19 | T1: gate 0–6 with 2c and 5b regenerated from the edited `RULES.md` (`captures/gate_2026-12-19_p34-t1.txt`); controls: 1b's identity block with the old `run` in its list; step 4's block with `EFFORT=high` exported | `PRODUCT_B=12 AUDIT_B=5 TOTAL_B=17`, the product list the seven new names with `build`, `lib/common.sh`, `preload`, `publish`, `scripts/loader-test`; `env ok`; both `shellcheck ok`; `parser ok`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (4 engine, 15 server: 153 engine flags known)`; eight `pack flags ok` naming the new files; `imports ok (89 serve modules)`; `server env ok`; no `FAIL`, exit 0. Controls: `FAIL(1b) missing product bash: run`; `FAIL(dry:muse) missing: --reasoning-effort xhigh` (and `muse-default`, `m5`, `m5-default`, `qwen4`) | 1 each | the step 4 FAIL labels keep their short tags (`dry:m5`, `dry:muse`): labels, not file names |

## Notes / Deviations

- T1: `sed -i` on `CLAUDE.md` replaced the symlink with a regular file (`git status`: `T CLAUDE.md`), caught before the commit; the text went to `AGENTS.md` and the link `CLAUDE.md -> AGENTS.md` was made again, so the index's `120000` entry is unchanged. Edit `AGENTS.md`, never `CLAUDE.md`, with an in-place tool.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
