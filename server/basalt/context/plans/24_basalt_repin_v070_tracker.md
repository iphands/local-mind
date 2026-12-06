# Plan 24 — Repin Basalt to v0.7.0 (`bf55f01`) for the new Qwen4 pack, and retire `patches/0002` — Tracker

## Overview

- Status: 50% complete (2/4 tasks)
- Start date: 2026-12-05
- Plan: `context/plans/24_basalt_repin_v070.md`
- Evidence: the table below; the build log in `captures/` (gitignored). Test environment: host `cosmo`,
  RTX PRO 6000 (GPU 0), packs on NFS.

## Resume Instructions

1. Read `server/basalt/CLAUDE.md`, `context/plans/RULES.md` (in full), then `24_basalt_repin_v070.md`.
2. Environment: docker as yourself; `shellcheck`; `python3` with `jinja2` (gate step 2c); `/mnt/noir`
   mounted; the gate's scratch paths pointed at a directory that exists.
3. Ordering: T1 → T2 → T3 → T4. **T1's `versions.env` edit and the patch removal stay uncommitted until
   the owner's `./build` has made the image**: gate steps 5, 5b and 6 need one, and step 2c's new form
   fails on the old pin.
4. Commit per task as `[basalt][P24][T<n>][<topic>] <summary>`, with **this tracker's row in the same
   commit**. Never push.
5. Rule P1: other writers are live here. Stage explicit paths; re-read `SERIES.md` before editing it.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: repin to `bf55f01`, retire `0002`, rework gate step 2c, owner build, gate on the new image | `versions.env`, `patches/`, `RULES.md`, `README.md` | done | The pin landed alone in `425702e` (the owner's commit, same bytes as the agent's edit); this row's commit carries the rest. The owner's `./build` (2026-12-05 17:46 PST) made image `1fe53cec326e` = `cu1343-sm120-bf55f01`, labels `ai.basalt.ref=bf55f01d…`, `ai.basalt.patches=0001-buffered-io-switch.patch:9749aedd8f99` only; `0001` applied with offsets only. Gate 1–6 with 5b pass on it, with step 2c in its new form; both negative controls fire (Evidence rows 3–4). |
| 2 | T2: owner boot, `./run-qwen4` on the new pack | tracker Evidence | done | The owner's boot of 2026-12-05 17:47:30 PST on `1fe53cec326e` (engine `v0.7.0`) loads the 2026-12-05 pack in 15.0 s with no missing-section line, every expert on the card, 6 slots × up to 400000, DFlash 2 drafting; 851 of 851 requests `end=stop`, no error line, by 22:08 PST (Evidence row 5). **Not seen**: a client turn's tool calls (the server log does not show them; the client's store was not read). `./run`, `./run-hy4`, `./run-ink` are not booted on this image: recorded when used, or `skipped` at T4. |
| 3 | T3: close Plan 23 as superseded | `23_*` → `abandoned/`, `SERIES.md` | pending | |
| 4 | T4: harvest and close | `context/`, `SERIES.md` | pending | |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-05 | T1 agent half, before the build: `git fetch --tags origin`; `patch --fuzz=0 --dry-run` of both patches on an export of `v0.7.0`; step 2c's probe and `serve.tests.test_content_fences` on the unpatched export; a `grep -F` of every launcher flag at both pins; `PREFLIGHT_ONLY=1 ./build` | `v0.7.0` → `bf55f01`, 469 commits on. `0001`: offsets +1, +26. `0002`: `4 out of 4 hunks FAILED`. Probe: `calls=['write'] tag_in_content=False`; tests `OK`. Flags: all present at both pins. `== patch fits: 0001-buffered-io-switch.patch`, `preflight ok`, tag `cu1343-sm120-bf55f01` | 1 | the plan's Key Facts |
| 2026-12-05 | T1 after the owner's `./build` (log `captures/build_2026-12-05_bf55f01.log`): `docker image inspect`; the log's patch lines | `1fe53cec326e`, 3,795,070,114 bytes, created 17:46:59 PST; `cu1343-sm120`, `cu1343-sm120-bf55f01` and `latest` name it. Log lines 48–53: three files patched, hunks at offsets 1 and 26, no fuzz, no `FAILED`; `[544/551] Linking CXX static library libmodels.a`, image written | 1 | |
| 2026-12-05 | T1: project gate 1–6 with 5b on that image (blocks of `RULES.md` § *Project gate* run in order, scratch paths in the session scratchpad) | `INTERPRETER bash=5.3.20(1)-release python=3.14.10`; `PRODUCT_B=8 AUDIT_B=5 TOTAL_B=13`; `env ok`; both `shellcheck ok`; `parser ok (HEAD, 1 patches: pinned call, patched call, fence tests OK)`; `preflight ok`; `dry-run ok (image: iphands/basalt-blackwell:cu1343-sm120)`; `flags ok (3 engine, 15 server: 143 engine flags known)`; five `pack flags ok`, `--max-running 3`, `1`, `1`, `4`, `6` for `./run`, `--single`, `./run-hy4`, `./run-ink`, `./run-qwen4`; `imports ok (58 serve modules)`; no `FAIL`; exit 0 | 1 | 143 engine flags, against 142 at `fb5945a` (Plan 21 tracker) |
| 2026-12-05 | T1 controls: step 2c with `GATE_2C_REV=fb5945a`; step 5 with `EXTRA_ARGS=--no-such-flag` | 2c: `pinned (fb5945a): calls=[] tag_in_content=True`, `FAIL(2c) the pinned parser sends the call as text: …`, `FAIL(2c) the patched parser does not take the call` (no serve-side patch is left to apply). Step 5: `FAIL(flags) --no-such-flag` | 1 | both fire |
| 2026-12-05 | T2, read-only at 22:08 PST from the owner's running container: `docker inspect basalt`, `docker logs basalt`, the engine log in `storage/cache/basalt/d166f6874408747a/`, `docker exec basalt /opt/basalt/bin/basalt --version`. The agent sent no request | image `1fe53cec326e`, started 2026-12-06T01:47:30Z, 0 restarts; `--version` → `v0.7.0`. The engine log's earlier start on the `fb5945a` image (01:33:04Z) has the `lacks … hc8 section` error; this one has none. `dense_i8: 1355 MiB of int8 projections`; `dflash2: draft head over 40282 listed tokens and 1024 context rows`; `placed n-gram table 10.7GiB 2.6s`; `loaded 19.6GiB 15.0s cuda0=19.1GiB ram=0.5GiB`; `every expert is resident`; `kv 0.5/27.4GiB cuda0 elastic slots=6`; `slots 6 × up to 400000 ctx`; `video on, FFmpeg 6 (libavformat 60.16.100)`. 851 `done` lines, 851 `end=stop`, no `error`/`fail` line; largest prompt 312,692 tokens; 795 replies of 100 tokens or more at 41.7 to 1,150.9 tok/s | 1 | one evening's use, not a bench. 19.6 GiB loaded against 19.4 GiB for the old pack on `fb5945a` (Plan 21 tracker); 15.0 s against 26.5 s (the n-gram table is 10.7 GiB IQ4_NL, was 20.3 GiB) |

## Notes / Deviations

- The plan was written after T1's agent half had run and while the owner's build ran (owner: "Hurry and I
  will run the build"). Its Key Facts are that half's output. The pin edit was committed on its own by the
  owner (`425702e`, 2026-12-05) before the plan commit; the rest of T1 stayed uncommitted until the gate ran.

## Follow-ups

| Follow-up | Why | Lands in |
|-----------|-----|----------|
