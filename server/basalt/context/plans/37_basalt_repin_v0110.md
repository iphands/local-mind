# Plan 37 — Repin Basalt to v0.11.0 (`14a54d7`) and rebuild the image

> **Status**: in-progress
> **Created**: 2026-12-22
> **Depends on**: Plan 36 T1 (the pin `313e289` this starts from, both patches in their present form); Plan 12 T1 (`patches/0001`); Plan 25 T4 (`patches/0003`, `scripts/loader-test`); Plan 01 (the image recipe, `./build`, the gate)
> **Goal**: `versions.env` pins Basalt `14a54d72362ff3c92d15acc19fd3054cf20bc3b6` (v0.11.0); the image built from it carries both patches, the full gate passes on it, and a launcher serves on it.
> **Agent**: implementation agent

---

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: The owner asked for the v0.11.0 release, 402 commits past today's pin. No flag is removed, both patches apply
unchanged and nothing the Dockerfile copies or installs moved, so the edit is the pin alone.

**Deliverables**:
1. `versions.env` at `14a54d72…`, the owner's image, gate 1–6 with 2c and 5b on it, `README.md`.
2. An owner boot on the new image.
3. Changed facts harvested into `context/`.

**Estimated effort**: Small (the agent's work is done in one session; then the owner's build and a boot).

---

## Scope

**In**: `versions.env`, `README.md`, plan bookkeeping, `context/` harvest.
**Out**:
- New engine options: `--conversation-cache-page-lock`, `--vision-cache-mib`, `--listen-fd`, `--spec 32`, a `--prompt-cache-every`
  that now works. `EXTRA_ARGS` reaches them; a default is its own plan.
- Build options `BASALT_HOST_TUNE`, `BASALT_PGO`, `BASALT_BOLT` (off by default). A build-flag change is its own plan.
- An API key by default on `:8700`.
- The open rows of earlier plans, Plan 36 T3 included.

If a fix needs to cross this line, **stop** and record the blocker in the tracker.

---

## Context

The owner (2026-12-22): "https://github.com/jesdga95/basalt/releases — Repin to 0.11.0". It follows Plan 26 (a repin with no
re-fit).

### Pre-Identified Bug/Issue

N/A — a requested upgrade. Today's behavior: `grep ^BASALT_SHA versions.env` → `BASALT_SHA=313e289439f9bcc60fe0eb03a5d9c71581c76e8c`.

### Why the patches keep their bytes

Both apply with `--fuzz=0`; `0003` only with line offsets. Re-generating it for the offsets would change its label hash and nothing
else, so it stays, as at Plans 26 and 31 T5. *Rejected*: a refresh of the patch and its "Fits … at `313e2894`" header line.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| New pin | `14a54d72362ff3c92d15acc19fd3054cf20bc3b6`, the commit of tag `v0.11.0` (tag object `64fb4681`); `313e289` is its ancestor | `git ls-remote --tags`, `git describe --tags`, `git merge-base --is-ancestor`, 2026-12-22 |
| Distance | 402 commits; 1034 files, +76037 −10127 | `git log --oneline 313e289..14a54d7`, `git diff --shortstat` |
| Flags | none removed (`docs/changelog/0.11.0.md` § *Upgrading*); all 20 flags the launchers' dry runs pass are in the new `data/flags.toml` | the changelog; a grep of each flag, 2026-12-22 |
| Changed defaults | `--prompt-cache-every` 0 (the old 16384 was read by nothing), `--conversation-cache-park-mode auto`, `--ram-reserve-mib` taken from host RAM. The launchers pass none of them; `--max-running`, `--spec` and `--kv-pool` defaults are as before | § *Upgrading* |
| Changed output | greedy replies can differ in wording from v0.10.0 on Muse Glimmer 1.5 and Mistral 5 Nano | § *Upgrading* |
| Build inputs | `pyproject.toml`, `uv.lock`, `cmake/python_env.cmake` and upstream's `Dockerfile` unchanged; the FFmpeg ABI files unchanged, so the image's four release-6 libs stay right | `git diff --stat` of those paths prints only `serve/doctor.py` |
| Loader | upstream's `Loader::run` can now fill a host range from the card reads that cover it (`mirrors()`): such a host item queues no task, and each card task copies its piece to the host after its staging. It is keyed by item, so it holds in whatever order `0003` sorts the tasks | the patched `src/core/loader.cpp`, read 2026-12-22 |
| Config editor | the web console can rewrite the server's `--config` file, with no API key, for anyone on the private network. No launcher passes `--config`, and with none there is no file it can write | `docs/console.md` § *The config editor*; `ConfigEditor.path` is `None` then; `grep -- --config run-* lib/common.sh` finds none |

---

## Step-by-Step Tasks

### T1: Repin to v0.11.0; owner build; gate on the new image

**File**: `versions.env`, `README.md`

**What to do**:
1. Agent (done at the plan commit, uncommitted): the pin and its comment, `README.md` § *Status*, § *Pins* and the tag lines,
   `PREFLIGHT_ONLY=1 ./build`, `GPU=none scripts/loader-test`, gate 0–4 with 2c.
2. **Owner**: `./build`.
3. Agent: image id and labels; the log's patch lines; `basalt --version`; gate 1–6 with 2c and 5b; the controls of 5 and 5b; commit.

**Before/After**: `BASALT_SHA=313e289439f9bcc60fe0eb03a5d9c71581c76e8c` → `BASALT_SHA=14a54d72362ff3c92d15acc19fd3054cf20bc3b6`.

**Verify**:
```bash
PREFLIGHT_ONLY=1 ./build 2>&1 | tail -1                    # preflight ok
GPU=none scripts/loader-test | tail -2                     # loader_test: ok, == exit:   0
docker image inspect iphands/basalt-blackwell:cu1343-sm120-14a54d7 --format '{{index .Config.Labels "ai.basalt.ref"}} {{index .Config.Labels "ai.basalt.patches"}}'
docker run --rm --network none iphands/basalt-blackwell:cu1343-sm120-14a54d7 --version    # v0.11.0
EXTRA_ARGS=--no-such-flag <gate step 5>      # → FAIL(flags) --no-such-flag
EXTRA_ARGS='--ple-io disk' <gate step 5b>    # → FAIL(pack-flags) …
# + the full project gate 1–6 with 2c and 5b
```

**Expected observation**: confirmed by the label `14a54d72…` with `0001-buffered-io-switch.patch:c5b322e36862` and
`0003-load-in-file-order.patch:52c59f2526ea`, `v0.11.0`, `flags ok`, `pack flags ok` for all ten launcher modes, `imports ok` and
`server env ok`. Refuted by any `FAIL`, a build error, or a 5b message other than the accepted one. If it cannot be fixed in scope,
`IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-313e289` stays the rollback.

**Commit**: `[basalt][P37][T1][pins] repin Basalt to v0.11.0 (14a54d7)`

### T2: Owner boot on the new image

**File**: the tracker's Evidence

**What to do**: the owner boots a launcher (`./run-two` is the one running today); the agent reads the container (`docker inspect`,
`docker logs`, the engine log) and records the start line, the buffered-io and file-order lines and the request outcomes.

**Verify**: `docker inspect basalt --format '{{.Image}}'` is T1's image; then the project gate.

**Expected observation**: weights loaded, `BASALT_BUFFERED_IO=1` and the file-order line in the log, requests `end=stop`. Refuted by a
load error or requests that end in an error. One boot's decode rate against Plan 36's is noise unless the traffic is alike.

**Commit**: `[basalt][P37][T2][boot] record the owner's boot on the v0.11.0 image`

### T3: Harvest and close

**File**: `context/distilled.md`, `context/plans/SERIES.md`

**What to do**: what this repin needed; the loader's mirrored host reads beside `0003`; the config editor and why it has nothing to
write here. Then `git mv` to `completed/` and mark `SERIES.md`.

**Verify**: re-read each entry after writing it; then the project gate.

**Commit**: `[basalt][P37][close] Basalt repin to v0.11.0: <outcome>`

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `versions.env` | `BASALT_SHA` and its comment | P0 |
| `README.md` | § *Status*, the pin and tag lines | P1 |

---

## Open Questions / Risks

1. **Risk: T1's files are dirty until the owner's build** (Project Rule P1), and until then a launcher finds no image for the pin.
   *Mitigation*: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-313e289` boots the current image. The running `./run-two`
   containers are not touched.
2. **Risk: `0003`'s card path is proven host-only.** *Mitigation*: T2's boot loads through it; `scripts/loader-test` on the card is
   the owner's, with the GPU free.
3. **Risk: a later launcher that passes `--config` would let the private network rewrite it.** *Mitigation*: T3 records it; such a
   launcher needs an API key.

---

## Verification Checklist

- [ ] T1: the image's `ai.basalt.ref` label is `14a54d72362ff3c92d15acc19fd3054cf20bc3b6`, `ai.basalt.patches` names both patches at their present hashes, `--version` says `v0.11.0`, gate 1–6 with 2c and 5b pass on it and the controls of 5 and 5b fail
- [ ] T2: a launcher on that image loads its pack and serves requests `end=stop`
- [ ] T3: each harvested fact is in the file the tracker names, re-read after writing (Rule D)
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
