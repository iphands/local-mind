# Plan 22 — FFmpeg runtime libs in the image: video input on

> **Status**: in-progress
> **Created**: 2026-12-04
> **Depends on**: Plan 21 (its Qwen4-35B-A3B pack is what video is proved on; this does not wait for 21 to close)
> **Goal**: The image built from the pinned Dockerfile carries FFmpeg 6.x's four runtime libraries, so `basalt serve` finds video input at boot and a Qwen4/Flash-Next request can send a video.
> **Agent**: implementation agent

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## Gate status

- owner-only listing: `aab418e` — `git log --oneline -S'owner-run' -- context/plans/RULES.md` (newest; the § *Prerequisites* line making steps 3–6 owner-run predates every commit of this plan, and `git log --oneline -S'docker-blocked'` names the same commit as its newest).
- first invocation: this plan's `[P22][plan]` commit of 2026-12-04 (docs-only, `SCOPE_HITS=0`); its SHA is recorded in the tracker's Notes at T1. The T1 commit is surface (`Dockerfile`), invokes no carve-out, and stays un-done until the owner runs gate 3–6 and the T2 build.

---

## TL;DR

**What**: Add FFmpeg 6.x's four runtime shared libraries to the Dockerfile's runtime stage so Basalt's video-input probe finds them; the image can then serve video (decoded on the CPU).

**Deliverables**:
1. `Dockerfile`: the four release-6 libs (`libavformat60 libavcodec60 libavutil58 libswscale7`) added to the runtime `apt-get install`, plus a build-time `ldconfig` assertion so the image cannot ship video-less silently.
2. A rebuilt image and an owner boot of `./run-qwen4` whose log flips to `video  on, FFmpeg 6 (…)`, plus one real video request answered.
3. Findings harvested (`distilled.md` ABI row + package names, `high_level.md` dependency note).

**Estimated effort**: Small–Medium (half day) — the code change is one Dockerfile hunk; the bulk is the owner's build, container recreate and boot.

---

## Context

Basalt never ships or links FFmpeg: `src/vision/ffmpeg_api.cpp` `load_ffmpeg()` dlopens libavformat/libavcodec/libavutil/libswscale at startup, walking FFmpeg releases 9→6 newest-first and taking the first release whose four libraries are all present (`include/basalt/vision/ffmpeg_abi.hpp`, `kAbiRows`). The image has none of them, so the server prints `video off, no FFmpeg libraries found` and refuses video requests. Images already work (`--vision dynamic`, `images=on`); only video is missing. Qwen4 (Flash-Next arch, Plan 21) is a video model, so this is the pack to prove it on.

This was scoped out before: Plan 08 § Scope lists "video/FFmpeg" as out, and Plan 21's tracker records "Video is off: the image has no FFmpeg". This plan adds it.

### Pre-Identified Bug/Issue

This is a feature, not a bug; the command below shows today's behavior (owner's `./run-qwen4` boot, 2026-12-04):

```bash
$ ./run-qwen4
[server] weights  loaded, ctx=400000 images=on
[server] video    off, no FFmpeg libraries found (tried libavformat.so.63, libavformat.so.62, libavformat.so.61, libavformat.so.60)
```

`images=on` on the line above: only video is off. A video request is refused with that reason.

### Why apt packages, and why these four

- **apt runtime packages** (not a static/PPA FFmpeg, not the `ffmpeg` meta): Basalt dlopens the *system* FFmpeg shared libraries; the distribution's packages are what `docs/platforms.md` points at ("the distribution's runtime packages … found by the system loader"). The `ffmpeg` meta drags in the CLI and Recommends Basalt never dlopens; the four versioned names are exactly Basalt's dlopen set and double as documentation. The base is digest-pinned to Ubuntu 24.04, whose FFmpeg is frozen at 6.1.1, so the package names cannot shift under a rebuild.
- **These four** are Basalt's release-6 row: sonames `libavformat.so.60 / libavcodec.so.60 / libavutil.so.58 / libswscale.so.7`. All four must come from one release (the loader checks their version majors match); noble's single 6.1.1 source package is that guarantee. Listing all four explicitly (not relying on apt's dependency graph) is deliberate.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| Basalt dlopens FFmpeg at runtime; ships/links none | release 9→6; needs avformat+avcodec+avutil+swscale from one release | `vendor/basalt/src/vision/ffmpeg_api.cpp:81` `load_ffmpeg`; `include/basalt/vision/ffmpeg_abi.hpp:117` `kAbiRows` (read at fb5945a; pin confirmed clean) |
| Release-6 sonames | avformat.so.60, avcodec.so.60, avutil.so.58, swscale.so.7 | `ffmpeg_abi.hpp:121` (the `"6"` row) at fb5945a |
| Ubuntu 24.04 FFmpeg | 6.1.1, in the `universe` component | `docs/platforms.md:72` ("libavformat60 on 24.04"); the packages are in noble/universe (packages.ubuntu.com, fetched 2026-12-04, second session); whether the base image's sources enable universe — **T2 probe** |
| Package names | libavformat60 libavcodec60 libavutil58 libswscale7 | confirmed 2026-12-04 (second session): all four are in the ffmpeg 6.1.1-3ubuntu5 source package's `debian/control` and on packages.ubuntu.com; the T2 `apt-cache policy` probe still checks the base image's sources |
| `./run` already passes `--vision dynamic` | no launcher/flag change | `run:64` (VISION default), `run:151` |
| Qwen4/Flash-Next reads video; Hy4/Inkling do not | prove on Qwen4 | `vendor/basalt/docs/models/qwen4-35b-a3b.md` § *Images and video*; `vendor/basalt/README.md:80` |
| NVDEC: the libs are in noble's FFmpeg; the container's driver caps are the gap | noble's ffmpeg build-depends on `libffmpeg-nvenc-dev` ("autodetect: ffnvcodec", `debian/control` of 6.1.1-3ubuntu5) — cuvid/NVDEC is compiled in, as `docs/platforms.md` says ("the distribution packages … have it"); the toolkit injects only `compute,utility` by default, so NVDEC needs `NVIDIA_DRIVER_CAPABILITIES=…,video` — and no launcher sets it | **corrected 2026-12-04, second session** (owner's takeover): the first session's "Ubuntu FFmpeg has no cuvid path" was wrong; its launcher grep stands (no such env anywhere) |
| The "no video" doc lines are model-level, not image-level | `README.md:212` (run-hy4 table), `:250` (run-ink table), `run-hy4:28`, `run-ink:22` — all for models that don't read video; they stay accurate | read 2026-12-04; no change needed |

### Rejected Claims

- **"Add the `ffmpeg` meta-package instead"** — rejected: pulls the CLI + Recommends Basalt never uses; the four names are the dlopen set. (hoodie)
- **"apt-get install succeeding proves video works"** — rejected: on a partial set Basalt reprints the identical "video off" line. The proof is the boot line + a real video request, plus the build-time assertion. (neckbeard)
- **"The 'no video' README/launcher lines are stale and must change"** — rejected: they are in the Hy4-flash / Inkling 2 Mini tables, where "no video" is a model fact and stays true after FFmpeg is added. (read 2026-12-04)

---

## Step-by-Step Tasks

### T1: The Dockerfile FFmpeg libs + build-time assertion

**File**: `Dockerfile` (runtime stage, the `apt-get install` block)

**What to do**: Add `libavformat60 libavcodec60 libavutil58 libswscale7` to the existing `apt-get install --yes --no-install-recommends`. Append a `ldconfig` assertion to the same RUN so the build fails if any of the four sonames is absent. Put the explanatory comment **above** the RUN (not inline in the `&&`-chain — an inline `#` can swallow the package list).

**Before**:
```dockerfile
RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        ca-certificates \
        python3 \
        python3-venv \
    && rm -rf /var/lib/apt/lists/*
```

**After**:
```dockerfile
RUN apt-get update \
    && apt-get install --yes --no-install-recommends \
        ca-certificates \
        python3 \
        python3-venv \
        libavformat60 \
        libavcodec60 \
        libavutil58 \
        libswscale7 \
    && rm -rf /var/lib/apt/lists/* \
    && ldconfig \
    && ldconfig -p > /tmp/ldconfig.txt \
    && grep -qF 'libavformat.so.60 ' /tmp/ldconfig.txt \
    && grep -qF 'libavcodec.so.60 ' /tmp/ldconfig.txt \
    && grep -qF 'libavutil.so.58 ' /tmp/ldconfig.txt \
    && grep -qF 'libswscale.so.7 ' /tmp/ldconfig.txt \
    && rm -f /tmp/ldconfig.txt
```

**Verify**:
```bash
# model-free, no docker: the gate's syntax/count + shellcheck + versions.env steps
# (RULES.md § Project gate steps 1, 2, 1c). The Dockerfile itself is not in those sets.
# The assertion's real proof is the owner's build (T2): it must exit 0 with all four greps passing.
```
Expected: gate steps 1/2/1c pass; nothing else in the image changes.

**Commit**: `[basalt][P22][T1][ffmpeg] add FFmpeg 6 runtime libs + ldconfig assertion to the image` — tracker row in the same commit.

### T2: Owner pre-flight, then the build (owner-run; this shell has no docker)

**What to do** (owner):
1. Confirm FFmpeg resolves from the base image's sources (the `universe` component) and pin the size / codec deps — model-free, no GPU:
   ```bash
   docker run --rm nvidia/cuda:13.4.3-runtime-ubuntu24.04@sha256:f58bd7a0701fae3a2160f22e1d451b77b349bd9ef83dad76f5529aa413c149a8 \
     bash -lc 'apt-get update >/dev/null && apt-cache policy libavformat60 libavcodec60 libavutil58 libswscale7; \
               apt-get install --yes --no-install-recommends --dry-run libavformat60 libavcodec60 libavutil58 libswscale7 2>&1 | grep -i "newly installed\|additional disk"'
   ```
   Expect the four to resolve and ~tens of MB. If a codec backend that matters is a Recommends (e.g. AV1 → `libdav1d6`), note it; add that one lib only if a real video later fails on format.
2. `./build` — the T1 assertion must pass (all four sonames present), else the build fails by design.

**Verify**: `./build` exits 0; `docker image inspect` shows the new tag. Record the four `apt-cache policy` lines and the dry-run size in the tracker.

**Expected observation**:
- **Confirms if**: the four packages resolve and the build's ldconfig assertion passes.
- **Refutes if**: a package does not resolve (universe missing) or the assertion fails (a soname absent) — stop and diagnose, do not boot.

### T3: Owner recreates the container and proves video (owner-run)

**What to do** (owner): stop the running `basalt` container, then `./run-qwen4` (a host reboot is not needed; `./run` refuses while a `basalt` container is up). Then:
1. `docker logs basalt` must flip to `video  on, FFmpeg 6 (…)`.
2. Send **one real video request** to `:8700` (a Qwen4/Flash-Next pack) and read the reply.

**Verify**: the boot line and the video reply are quoted verbatim in the tracker.

**Expected observation**:
- **Confirms if**: `video on, FFmpeg 6` and a video request returns a coherent reply.
- **Refutes if**: the line still reads `no FFmpeg libraries found` (the pin dlopens sonames these packages don't provide — wrong FFmpeg major), or a video request is refused / fails to decode (note the format; see T2's codec note).
- **Decode is expected on the CPU** (NVDEC is out of scope — see Risks). The box already runs a CPU expert pool; per-frame decode is a real capacity cost, not noise.

### T4: Harvest and close

**What to do**: record the confirmed ABI row + package names in `distilled.md`; the dependency rationale in `high_level.md`. The "no video" lines are model-level and stay (see Key Facts) — no change. The README gains one video sentence where the models read it — in the commit that records T3's proved boot, not before (Rule B6; the image is not rebuilt until T2, so no README claim precedes the proof). Move this plan + tracker to `completed/`, mark SERIES done.

**Commit**: `[basalt][P22][T4][harvest] record FFmpeg video findings; close`.

---

## Critical Files

| File | Change | Priority |
|------|--------|----------|
| `Dockerfile` | +4 FFmpeg libs, +ldconfig assertion, +comment | P0 |
| `context/plans/22_ffmpeg_video.md` / `_tracker.md` | this plan | P0 |
| `context/plans/SERIES.md` | register Plan 22 | P1 |
| `README.md` | one video sentence, with T3's proved boot (Rule B6) | P1 |
| `context/distilled.md`, `context/high_level.md` | harvest (T4) | P2 |

---

## Open Questions / Risks

1. **Risk: video opens an unauthenticated CPU-exhaustion path.** `:8700` currently has no API key ("open to the network"). Video turns on a CPU-bound decoder that accepts client-supplied frames, on a CPU already committed to the expert pool. *Mitigation*: the owner decides whether `--api-key` becomes non-optional before video goes live; until then video is reachable by anyone on the LAN. (neckbeard)
2. **Risk: NVDEC is out of scope → CPU decode.** The container injects only the `compute,utility` driver capabilities by default, so the driver's codec libraries are absent and frames decode on the CPU. noble's FFmpeg itself has the cuvid path (Key Facts), so GPU decode is a launcher env away (`NVIDIA_DRIVER_CAPABILITIES=compute,utility,video` on run, run-hy4 and run-ink — run-qwen4 goes through ./run), not a custom FFmpeg build. *Mitigation*: accepted for this plan; GPU decode, if wanted, is its own plan row (the tracker's Follow-ups). (neckbeard; rationale corrected 2026-12-04, second session)
3. **Question: does a specific video format need an extra codec lib?** `--no-install-recommends` skips Recommends — but libavcodec60's hard deps already cover the common formats: libaom3, libdav1d7, libvpx9, libx264-164, libx265-199, libswresample4 (packages.ubuntu.com, 2026-12-04, second session). *How we'll settle it*: T3's real video request; if it fails on format, add that one lib. (hoodie; dep list checked 2026-12-04)
4. **Question: is the `universe` component present in the base?** *How we'll settle it*: T2's `apt-cache policy` probe before the owner burns a build. (neckbeard)

---

## Verification Checklist

- [ ] T1: gate steps 1/2/1c pass on the commit; the Dockerfile hunk matches the After block.
- [ ] T2: `./build` exits 0 with the ldconfig assertion passing; four `apt-cache policy` lines + dry-run size recorded in the tracker.
- [ ] T3: `docker logs basalt` shows `video  on, FFmpeg 6`; one real video request answered; both quoted in the tracker.
- [ ] All: the project gate (Rule A) passes on the final commit (steps 3–6 owner-run — this shell has no docker).
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read.
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C).