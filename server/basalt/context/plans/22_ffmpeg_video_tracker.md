# Plan 22 — FFmpeg runtime libs in the image: video input on — Tracker

## Overview

- Status: 0% complete (0/4 tasks; T1 committed, blocked on the owner's gate 3–6)
- Start date: 2026-12-04 (T1 staged)
- Plan: `context/plans/22_ffmpeg_video.md`
- Evidence: this tracker; the owner's pastes of `./build`, `docker logs basalt`, and one video request go in the Evidence table. This agent shell has **no docker** (socket permission denied), so every docker step is owner-run.

## Resume Instructions

1. Read `AGENTS.md`, `context/plans/RULES.md` (in full), then `22_ffmpeg_video.md`.
2. Environment: none special. Docker is owner-only here; the agent runs only the model-free gate steps.
3. Ordering: T1 (Dockerfile, staged) → T2 (owner pre-flight + build) → T3 (owner recreate + boot + video) → T4 (harvest). T2/T3 are blocked on the owner.
4. Commit per task as `[basalt][P22][T<n>][<topic>] <summary>`, with this tracker's row in the same commit.

## Open Unknowns

- Does the base image's apt sources include `universe` (where FFmpeg lives)? — settle in T2.
- Does any video format need a codec lib that `--no-install-recommends` skips? — settle in T3.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: Dockerfile FFmpeg libs + ldconfig assertion | `Dockerfile` | blocked | committed 2026-12-04 on the owner's instruction ("make commits") **before** gate 3–6, which a surface commit cannot skip (SCOPE_HITS=1: the Dockerfile). Not done until the owner runs gate 3–6 and the T2 build — `PREFLIGHT_ONLY=1 ./build` is the first check that exercises this Dockerfile (Rule A.6). Gate 1a/1b/1c/2/2b pass (Evidence). |
| 2 | T2: owner pre-flight + build | (owner) | pending | docker-blocked (owner) |
| 3 | T3: owner recreate + boot + one video | (owner) | pending | docker-blocked (owner) |
| 4 | T4: harvest + close | `context/` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid`.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-04 | owner `./run-qwen4` boot (pre-fix) | `video off, no FFmpeg libraries found (tried libavformat.so.63, libavformat.so.62, libavformat.so.61, libavformat.so.60)`; line above reads `images=on` | 1 | the behavior this plan changes; quoted in the plan's Pre-Identified section |
| 2026-12-04 | `git -C vendor/basalt rev-parse HEAD` | `fb5945a3208863664524124014518fa8a9ec9524`, clean | 1 | the pin the ABI row is cited at |
| 2026-12-04 | `docker version` in the agent shell | `permission denied` on `/var/run/docker.sock` | 1 | confirms every docker step is owner-run |
| 2026-12-04 | second session (owner's takeover): model-free gate steps 1a/1b/1c/2/2b on the tree as staged by the first session | `INTERPRETER bash=5.3.15(1)-release python=3.12.16`; no `FAIL`; `PRODUCT_B=8 AUDIT_B=5 TOTAL_B=13`; `env ok`; `shellcheck ok (product)`; `shellcheck ok (audit)` (5 files) | 1 | steps 3–6 need docker — owner-run, and required for the T1 commit (the Dockerfile is carve-out surface) |
| 2026-12-04 | second session: the four package names + noble's ffmpeg build flags | all four in noble/universe (packages.ubuntu.com; the ffmpeg 6.1.1-3ubuntu5 source package's `debian/control`); libavcodec60 hard-depends on libaom3, libdav1d7, libvpx9, libx264-164, libx265-199, libswresample4; build-depends on `libffmpeg-nvenc-dev` ("autodetect: ffnvcodec") → cuvid/NVDEC compiled in | 1 | corrects the Key Fact "Ubuntu FFmpeg has no cuvid path"; whether the base image's sources enable universe is the T2 probe |
| 2026-12-04 | second session: pre-commit scope check + gate, docs commit `c83371a` | `FILES=3 SCOPE_HITS=0`; `INTERPRETER bash=5.3.15(1)-release python=3.12.16`; no `FAIL`; `PRODUCT_B=8 AUDIT_B=5`; `env ok`; both shellcheck sets ok — raw output `captures/gate_2026-12-04_p22-plan.txt` | 1 | carve-out conditions (1)–(4): named in the commit, listing predates, `SCOPE_HITS=0`, class none |
| 2026-12-04 | second session: pre-commit scope check + gate, T1 commit (this row's commit) | `FILES=2 SCOPE_HITS=1` (Dockerfile); gate lines in `captures/gate_2026-12-04_p22-t1.txt` | 1 | surface commit: no carve-out available; gate 3–6 outstanding — the owner directed the commit before them ("make commits", 2026-12-04); the T1 row stays blocked until they run |

## Notes / Deviations

- Both reviewers confirmed the four-lib approach. Neither could read the pin's dlopen sonames from their vantage, so the ABI row is cited from `ffmpeg_abi.hpp` at fb5945a (read by the agent; pin confirmed clean).
- The "no video" lines in `README.md:212/:250`, `run-hy4:28`, `run-ink:22` are in the Hy4-flash / Inkling 2 Mini tables — model-level facts, not image-level. They stay accurate after FFmpeg is added; no change (resolves the reviewers' "stale docs" caution).
- NVDEC/GPU decode deliberately out of scope (CPU decode); see plan Risks 1–2.
- 2026-12-04 (second session, owner's takeover): the first session staged T1 and stopped; the corrections below are in place, each dated and attributed in the plan. Its verdicts stand where they are right (the launcher grep, the four-lib scope, the build-time assertion).
- The first session's Key Fact "Ubuntu FFmpeg has no cuvid path" was wrong, from review rather than from the package: noble's ffmpeg build-depends on `libffmpeg-nvenc-dev` ("autodetect: ffnvcodec") — cuvid/NVDEC is compiled in. The container's NVDEC gap is the driver capabilities (toolkit default `compute,utility`), not the FFmpeg build; the follow-up is one env line on the launchers, not a custom build.
- The four package names and the ABI row were re-checked against noble (packages.ubuntu.com and the ffmpeg 6.1.1-3ubuntu5 source package's `debian/control`): all four exist, and libavcodec60 hard-depends on libaom3, libdav1d7, libvpx9, libx264-164, libx265-199, libswresample4 — the common formats need no Recommends.
- `run-qwen4` carries uncommitted owner edits (2026-12-04 14:39: `PARALLEL=6`, `EFFORT=xhigh`) that gate step 4's qwen4 check does not expect (`--max-running 3`, `--reasoning-effort high`); they must be resolved before the owner runs gate 3–6 for the T1 commit. Not this plan's to fix.
- Gate status, first invocation: `c83371a` (`[basalt][P22][plan]`, docs-only, `FILES=3 SCOPE_HITS=0`, class none — the plan's § *Gate status* pair with listing `aab418e`). The T1 commit is surface and invokes no carve-out: the owner directed it before gate 3–6 ("make commits", 2026-12-04); the row above stays blocked until they run.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| GPU (NVDEC) video decode | noble's FFmpeg has the cuvid path already; the container needs `NVIDIA_DRIVER_CAPABILITIES=compute,utility,video` on run, run-hy4 and run-ink (toolkit default `compute,utility` has no codec libs) — a launcher change, not a new FFmpeg build | a later plan (owner decision) |
| `--api-key` before video goes live | video is an unauthenticated CPU path on :8700 | owner decision; this plan's Risks |