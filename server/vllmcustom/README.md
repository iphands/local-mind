# vllmcustom — source-built, sm120-optimized vLLM

A self-owned vLLM build for the **RTX PRO 6000 Blackwell (sm_120)**. No prebuilt
images: PyTorch, FlashInfer, and vLLM are all compiled from source for
`TORCH_CUDA_ARCH_LIST=12.0` on CUDA 13.

## Layout

```
container/   build, push, Dockerfile, and the build helpers (preflight, slice-setup, gc-setup)
common/      the shared launcher mechanism every */run sources
qwen/        run — Qwen3.5 / Qwen3.6
laguna/      run — Laguna-S DFlash
qwen3.8-flash-next/  run — Qwen3.8-Flash-Next 180B on one GPU from OUR image built from a vLLM main snapshot (VLLM_REF=main); also serves base Qwen3.8 (27B) checkpoints, family auto-detected
                     run-legacy — same model from the upstream PR-branch image (what the model card measured)
muse/        run — Muse Glimmer, plus patches/ (the shims it mounts at /vllm-patches)
bench/       the measurement harness: bench, the sweeps, lib/, and all run artifacts
scripts/     one-off probes and per-model sweeps (mostly Muse)
context/     living memory — read context/AGENTS.md before new work
  plans/     the plan system: RULES.md is authoritative (gate, commit format, plan/tracker shape),
             SERIES.md holds the plan list, status and the north star
notes/ plans/ vendor/ models/
```

Each `*/run` serves one model family and owns its own settings — parsers, sampling
defaults, context length, patches. What they share is the plumbing, which lives in
`common/`: resolving the image, turning a model argument into the `/models` bind
mount, the docker flags, the `vllm serve` flags that are the same everywhere, and
the launch. `common/_run-lib.sh` documents the call order a launcher must follow;
`common/_model-lib.sh` is the model-path resolver on its own because a wrong answer
there changes a bind mount silently rather than failing.

`bench/` holds everything a benchmark writes, so wiping results is
`rm -rf bench/bench-logs`.

Every launcher uses the **same container name (`vllm`) and port (`8700`)** — only
one model is ever up at a time, so `./bench/bench` and every sweep script find
whichever one is running without being told which. Starting a second launcher
while one is up fails on the name conflict rather than quietly serving the wrong
model on another port.

All of them take the model as `$1`, in any of these forms, and print what they
resolved before doing anything slow:

```bash
./muse/run                                                # the default for that launcher
./muse/run ./models/vllm/RedHatAI/Muse-Glimmer-30B-NVFP4  # a path under models/vllm
./muse/run RedHatAI/Muse-Glimmer-30B-NVFP4                # or just the name
```

| script   | what it does |
|----------|--------------|
| `./container/build`| clone/pull pinned source into `$BUILD_DIR/src`, compile, tag image |
| `./container/build-qwen4`| temporary: `./container/build` on main + the unmerged Qwen4 PR (vllm#71659), tagged `cu1321-sm120-qwen4`. Refuses once the PR is in main |
| `./qwen/run`  | serve a model with the local image (GPU 0 only), OpenAI API on `:8700`. Default `Qwen3.5-122B-A10B-NVFP4` |
| `./muse/run`  | serve Muse Glimmer — same image, plus the shims in `muse/patches/` (see below). Default `RedHatAI/Muse-Glimmer-30B-NVFP4` |
| `./laguna/run`| serve Laguna-S with its DFlash drafter. Default `Laguna-S-2.1-NVFP4` |
| `./qwen4/run`| serve Qwen4-35B-A3B-FP8 from upstream's `vllm/vllm-openai:qwen4` image (pull it first); our own snapshot image cannot load it until vllm#71659 is in it (`./container/build-qwen4` until then) |
| `./qwen3.8-flash-next/run-legacy`| serve Qwen3.8-Flash-Next (180B-A6B) single-GPU via the `vllm/vllm-openai:qwen38-flash-next` PR-branch image — the only *published* build with a PLE CPU-offload path (vllm#53899); NOT the local build. The launcher the model card's numbers correspond to; kept for A/B. Default `primitive-ai/Qwen3.8-Flash-Next-mixed-NVFP4-FP8` |
| `./qwen3.8-flash-next/run`| **the default since 2026-09-13** (also takes base Qwen3.8 checkpoints such as `unsloth/Qwen3.8-27B-NVFP4`: the family is read from `config.json`, and the PLE/engram offload is only used for Flash-Next; `FAMILY=` overrides): the same model from the local **main snapshot** image (the `cu1321-sm120-main-vllm…` image built from `VLLM_MAIN_SHA` in `container/versions.env`, found by its `ai.vllmcustom.vllm.ref` label; built with `VLLM_REF=main ./container/build`), using main's merged single-GPU path (vllm#54371, `--engram-config '{"cpu_offload": true}'`) instead of the PR branch's offload worker. Carries two fixes the first boots needed (see its header): an `--hf-overrides` correcting the checkpoint's wrong `ple_embedding_dtype`, auto-detected from the shard; and `PYTORCH_CUDA_ALLOC_CONF=pinned_max_round_threshold_mb:1024`, because the 95.4 GiB table is one pinned allocation and torch's pinned allocator otherwise rounds it up to 128 GiB (measured: fails in 0.2 s without, pins in 35 s with) — plus the boot-timing `sitecustomize` mount (`container/patches/boot-timing/`) that prints a phase + GPU/host-memory + `gpu_memory_utilization` headroom report at serve-ready. It used to mount a third fix, a one-branch overlay of `ngram_embedding.py`; vllm#59431 landed it upstream and the overlay is deleted |
| `./bench/bench`| client-side TTFT + decode tok/s against `:8700`, logs `bench/bench-results.md` |
| `./bench/bench-wrapper`| sweep NVFP4-backend × MTP configs: start/stop vLLM per config, warmup, measure, print table |
| `./bench/bench-context`| large-context decode test: per backend, 3-turn convo + padded probes (8k–128k), TG-vs-depth |
| `./bench/make-test-convo`| build the static ~100k-token "summarize Quake II source" turn from `vendor/yquake2` into `bench/data/test-convo.json` |
| `./container/push` | `docker push` to `docker.io/iphands/vllm-blackwell` — by default whatever `./container/build` last built (`container/.last-build`). **Owner-only** (RULES.md Rule B1 #7) |
| `bench/lib/`   | the shared measurement client (`benchclient.py`) + the Python drivers the bench scripts invoke (`measure.py`, `ctxbench.py`) |

## Quick start

```bash
./container/build                              # first build compiles torch from source (slow; see below)
./qwen/run ./models/vllm/Qwen3.6-27B           # serves on http://localhost:8700/v1
./bench/bench baseline                         # measure tok/s of the running server
```

You must be able to open `/var/run/docker.sock` **as yourself**. Nothing in this project uses a
privilege helper, so `permission denied` on any docker line is a host-side access problem: read who
may open it (`stat -c '%U:%G %a' /var/run/docker.sock`) before guessing at a group name. If that group
isn't yours, the remedy is host-side too (`su -c "usermod -aG <group> $USER"`, then a **new login** —
groups never apply to a running shell); no script in this repo can fix it for you.

`models` is a symlink to `/mnt/noir/scratch/ai/llm/models`, so paths match the
old `server/vllm` scripts:

```bash
./qwen/run ./models/vllm/Qwen3.5-122B-A10B-NVFP4
./qwen/run                                     # same thing — that model is the default
```

## Default version set (mutually compatible)

vLLM `v0.29.0` pins these (see its `requirements/cuda.txt`), so they are the defaults. **All version
pins live in [`container/versions.env`](container/versions.env)** (with the reason for each);
`./container/build`, `./container/push` and `./qwen3.8-flash-next/run` read them from there:

| component  | ref/version | arch flags |
|------------|-------------|------------|
| CUDA       | 13.2.1 (`cudnn-devel-ubuntu24.04`) | — |
| PyTorch    | v2.13.0 (**from source**) | `TORCH_CUDA_ARCH_LIST=12.0` |
| FlashInfer | v0.6.18 (**from source**) | `FLASHINFER_CUDA_ARCH_LIST=12.0f` |
| vLLM       | v0.29.0 (**from source**) | `TORCH_CUDA_ARCH_LIST=12.0`, `VLLM_USE_PRECOMPILED=0` |
| torchaudio | v2.11.0 (**from source**, small) | `TORCH_CUDA_ARCH_LIST=12.0` |
| torchvision | 0.28.0 (`+cu132` wheel, `--no-deps`) | not perf-critical |

torchaudio 2.11.0 alongside torch 2.13.0 is not a typo — that is upstream's own pairing. The main
snapshot pairs torch 2.14.0 with torchaudio 2.11.1. `torchaudio-build` is `FROM torch-build`, so it
compiles against whichever torch the set uses.
torchaudio is built from source because 2.11.0 has no `+cu132` wheel and a `+cu130` one does
**not** work: torchaudio and torchvision both compare their compiled CUDA major.minor with
`torch.version.cuda` at import and raise (`PyTorch has CUDA version 13.2 whereas TorchAudio
has CUDA version 13.0`); transformers imports torchaudio at module load, so that error
kills `vllm serve` outright. torchvision's `+cu132` wheel exists, so it stays prebuilt;
`./container/preflight` checks it is published before anything compiles, and the
vllm-openai stage imports all three so a mismatch fails the build, not the first run.
`flashinfer-cubin` stopped publishing to PyPI after 0.6.13, so the build pulls it from
`--extra-index-url https://flashinfer.ai/whl/` (matching vLLM's `requirements/cuda.txt`).

### What the v0.29.0 bump changed (2026-09-11)

vLLM v0.29.0 (tagged 2026-09-08) moved exactly one pin relative to v0.28.0:
`flashinfer-python`/`flashinfer-cubin` 0.6.16.post3 → 0.6.18. torch, torchaudio and
torchvision are unchanged, `requirements/build/cuda.txt` and `use_existing_torch.py` are
unchanged, and the vllm-flash-attention commit it fetches (`06bdd47`) still contains the
two lines `container/patches/vllm-flash-attn-arch.py` edits. FlashInfer 0.6.18 keeps the
same PEP 517 backend, `FLASHINFER_CUDA_ARCH_LIST`, `flashinfer-jit-cache` layout and
`apache-tvm-ffi` build range — but it is **not** a ref bump only: 0.6.18 added a build-time
"dependency policy" (`ci/cuda-versions.json`, today `nvidia-cutlass-dsl[cu13]>=4.6.2a0`) that
the jit-cache backend returns from its `get_requires_for_build_wheel` hook. With
`--no-isolation`, `python -m build` only checks it and aborts (`ERROR Unmet dependencies`,
first build on 2026-09-12, ~70 s into flashinfer-build). The flashinfer-build stage now asks
`build_utils.get_build_dependency_requirements()` for the list and installs it; older tags have
no helper and declare nothing. The package stays in the build stage — vllm-openai takes vLLM's own
pin (`==4.6.2` at v0.29.0, `==4.7.1` on main).

Two things worth knowing that did **not** need a change:

- vLLM's `setup.py` (since v0.28.0) declares the Rust frontend (`vllm-rs`) and the
  `vllm._rust_tool_parser` PyO3 module as *optional* setuptools-rust extensions. The image
  has no cargo, so both are skipped, exactly as in the v0.28.0 image. The only bundled
  parser that requires the Rust module is `minimax_m3`; `qwen3_coder`, `poolside_v1` and
  the atem plugin are pure Python.
- `flashinfer-cubin` is pinned in `requirements/cuda.txt` but `setup.py` strips it from the
  wheel's `Requires-Dist` (it left PyPI after 0.6.13), so the final resolve never installed
  it and the v0.28.0 image fetched cubins into `~/.cache/flashinfer` at serve time. The
  vllm-openai stage now installs the same prebuilt wheel flashinfer-build already pulls.

### Snapshot builds from `main` (experimental)

The default set above is a tagged release, and stays that way. `VLLM_REF=main ./container/build`
builds a **pinned** `main` commit instead — `VLLM_MAIN_SHA` in `container/versions.env` (first taken at
`1ee4be4`, 2026-09-12, for vllm#54371 — single-GPU Qwen3.8-Flash-Next, see `./qwen3.8-flash-next/run`;
the bump history is in the `container/Dockerfile` header). `main` is *not* the moving tip: bump the sha on purpose, and
re-check its `requirements/cuda.txt` when you do. What differs from the release set at that sha:

| component | release (v0.29.0) | main snapshot (`VLLM_MAIN_SHA`) |
|---|---|---|
| FlashInfer | v0.6.18 | **v0.7.6** (`VLLM_MAIN_FLASHINFER_REF`; vllm#70075 from `708fea5`, 0.7.2.post1 from `40fe396` (vllm#63466), 0.7.2 from `fe8f214` (vllm#61913), was 0.6.18.post1 through `826e300`, 0.7.0 from `36f94d5`, 0.7.0.post1 from `47de9d4`, 0.7.1 from `4d9a8d6` (vllm#60948); cubin wheel is published). 0.7.2 (and 0.7.2.post1, same `pyproject.toml` mapping) also ships a top-level `b12x` compat package (b12x 1.5.0 embedded, flashinfer#5767), so the image carries b12x without the Plan 06 mount — see `container/patches/b12x/UPSTREAM`. 0.7.0 split the AOT jit-cache into a shim plus per-arch provider wheels (flashinfer#4514): flashinfer-build builds `flashinfer-jit-cache-sm120f` + the shim, and vllm-openai asserts the shim finds an sm120 provider |
| torch / torchaudio / torchvision | 2.13.0 / 2.11.0 / 0.28.0 | **2.14.0 / 2.11.1 / 0.29.2** (`VLLM_MAIN_TORCH_REF` / `VLLM_MAIN_TORCHAUDIO_REF` / `VLLM_MAIN_TORCHVISION_VERSION`; torch from `4d9a8d6` (vllm#52183), the other two from `708fea5` (vllm#55387)). `4d9a8d6` was the **first repin to move torch**, so the snapshot no longer shares the release set's torch. Consequence: `torch-build` is dead, the stages are a chain, so a snapshot bump that moves torch is a full multi-hour rebuild, not an incremental one |
| runtime deps (from PyPI) | — | + `instanttensor` (floor now `>=0.2.2`; the image already carried 0.2.2), cutlass-dsl 4.8.0, quack 0.6.5, transformers ≥ 5.16.1 (< 5.26.0 from `708fea5`, which resolves 5.25.1; < 5.23.0 / 5.22.1 from `ae525e9`; < 5.21.0 / 5.20.2 from `be03d19`), huggingface_hub ≥ 2.0.0 (vllm#64779, `ae525e9`), triton **unpinned** (our source-built torch declares none, so the vLLM layer takes the newest: 3.9.0 from `ae525e9`, where official torch 2.14.0 and vLLM's CI use 3.8.0; both Flash-Next launchers pass `TRITON_DEFAULT_FP_FUSION=1`, keeping 3.8/3.9's default of FMA fusion ON when triton 3.10 flips it OFF), `humming-kernels[cu13]==0.1.20` (vllm#68007 from `708fea5`; 0.1.18 from `be03d19`; 0.1.12 at `468663a`, 0.1.15 at `826e300`, 0.1.16 at `36f94d5`, 0.1.17 through `fe8f214`) — **on this launcher's default `--moe-backend`, so it is on the Flash-Next path** — `tokenspeed-mla==2.0.3` (2.0.2 at `4d9a8d6`, was 0.2.15; a major jump, MLA-only and off this path), and via flashinfer `nccl-extensions` / `nccl4py>=0.4.1`. The full `4d9a8d6` `requirements/cuda.txt` re-resolves clean with **no conflicts** (whole-graph `uv pip install --dry-run --upgrade` in the `g698e79f` image, 2026-10-15); torch moves to 2.14.0 as intended, and torch's own metadata additionally pulls `cuda-toolkit==13.0.3.0` and takes `nvidia-cuda-runtime` / `nvidia-cuda-nvrtc` **down** to 13.0.96 / 13.0.88 |
| system packages | — | **`libdw-dev`** in vllm-build, **`libdw1`** in vllm-openai: vllm#56876 repinned DeepGEMM (built for sm120) to the `vllm-project` fork, whose `deep_jit` submodule includes `<elfutils/libdwfl.h>` and `dlopen`s `libdw.so.1` for stack traces. Deliberately not in `base`, so torch/flashinfer layers stay cached |
| new CUDA extensions | — | `_deepselect_C` (10.0f only → empty target on sm120, nothing compiled); FlashMLA repinned, still 9.0/10.x only |
| vllm-flash-attention commit | `06bdd47` | `1b32c5c` (was `b273a02`, before that `9cd61de`) — both lines the sm120 patch edits are in its `CMakeLists.txt` exactly once (checked 2026-12-03) |
| wheel version | `0.29.0` | `0.36.0.dev<commit date>+g<sha7>` (`VLLM_NEXT_VERSION`; 0.36 because the v0.35.0 release branch was cut at `6b013f5`, 2026-12-01, before this sha) (`VLLM_VERSION_OVERRIDE`; `vllm --version` names the commit) |

The snapshot is tagged `cu1321-sm120-main` and `cu1321-sm120-main-vllm<next>.dev<commit date>-g<sha7>`
(the `+` of the PEP 440 local segment is not tag-legal, so it becomes `-`) and **never** `:latest`,
so `./qwen/run` and the other launchers keep the release build. The image records what it was built
from in the `ai.vllmcustom.vllm.ref` label (full sha for a snapshot, tag for a release), and
`./qwen3.8-flash-next/run` selects its image by that label against `VLLM_MAIN_SHA`, so it never needs
the tag typed in. `./container/push` pushes whatever the last successful build produced
(`container/.last-build`), and pushes `:latest` only when `:latest` *is* the image being pushed.

**Bumping the snapshot** used to be one edit. Since vllm#52183 it is the sha plus its four slots,
because `main` no longer borrows the release set's torch:

1. `container/versions.env`: set `VLLM_MAIN_SHA`, `VLLM_MAIN_FLASHINFER_REF` to that commit's
   `requirements/cuda.txt` flashinfer pin, and `VLLM_MAIN_TORCH_REF` + `VLLM_MAIN_TORCHAUDIO_REF`
   + `VLLM_MAIN_TORCHVISION_VERSION` to *its* torch pins. If the `torchaudio==` line moved, that is a
   source-build of a second ABI partner and worth stopping over. `./repin.md` is the
   full procedure; `./container/preflight` refuses any of the four that disagrees with the commit.
2. `PREFLIGHT_ONLY=1 VLLM_REF=main ./container/build` — seconds; refuses a mismatched pin.
   Read the output for *which* stages will rebuild: if torch moved, it is all of them.
3. `VLLM_REF=main ./container/build` — then `./container/push`, which is the **owner's step**, never
   the agent's (RULES.md Rule B1 #7).
4. `./qwen3.8-flash-next/run` — picks the new image up by label, and needs nothing: no launcher
   overlay replaces an upstream file any more. The `ngram_embedding.py` overlay it used to mount was
   superseded by vllm#59431 (main `c32513b`, 2026-09-30) and deleted at this pin; the launcher's
   `--hf-overrides` dtype probe and the pinned-RAM setting are both still required and unchanged.

Any other untagged ref works the same way but has to bring its own pins:
`VLLM_REF=<sha> FLASHINFER_REF=<its requirements/cuda.txt pin> ./container/build`, and — since
vllm#52183 — also `TORCH_REF=<its torch pin> TORCHVISION_VERSION=<its torchvision pin>` whenever that
commit wants something other than the release set's 2.13.0, because the `VLLM_MAIN_*` overrides apply
to `VLLM_REF=main` only. A bare `VLLM_REF=<recent sha>` therefore gets the release torch and is
refused by preflight rather than built quietly.

### Boot timing report (`container/patches/boot-timing/`)

`./qwen3.8-flash-next/run` mounts a `sitecustomize.py` through `PYTHONPATH`; it
wraps known upstream boot functions post-import rather than overlaying a file, so
there is nothing to re-derive on a snapshot bump — a renamed target just no-ops and
the report prints a `hooks NOT applied` line. Once uvicorn binds, the APIServer
prints one report: the phase waterfall, GPU memory attributed per phase (weights /
KV cache / CUDA graphs), host RAM, and a `gpu_memory_utilization` **headroom**
block — since the KV cache is the only util-scaled component, the floors are exact
arithmetic on measured bytes, not estimates. `BOOT_TIMING=0` disables everything
(the mount stays, the apport chain still runs); marks land per-container in
`/tmp/vllm-boot-timing/marks.log`, and `container/patches/boot-timing/test_boot_timing.py`
covers the renderer on any host without vLLM.

### NVFP4-CSF scales (`nvidia/Qwen3.8-Flash-Next-FP4-Local`)

That checkpoint stores every routed-expert NVFP4 block-scale matrix as a lossless compressed
pair, `<X>.weight_scale.nvfp4_csf_fixed` (uint8) + `…_exceptions` (uint32), declared per layer as
`weight_scale_encoding: "csf"` in `config.json`. Upstream vLLM reads it itself since vllm#64312
(in the main snapshot from `ae525e9`): `ModelOptMixedPrecisionConfig` adds a weights transform that
pairs the two streams and yields the ordinary `float8_e4m3fn` `<X>.weight_scale`, so HUMMING/Marlin
see a normal NVFP4 checkpoint. Our own overlay, `container/patches/csf-scale-decode/` (Plan 04),
did the same job from 2026-10-15 until the `ae525e9` repin removed it, so **an image older than
`ae525e9` cannot load this checkpoint any more**: it dies at the first MoE layer with
`has no parameter 'w2_weight_scale.nvfp4_csf_exceptions'`.

### b12x SM12x kernels (`container/patches/b12x/`)

vLLM carries b12x MoE / linear / attention kernels for SM12x, but the `b12x` package is an
optional extra (`setup.py` pins `b12x==1.5.1`) and the image ships no extras, so `MOE_BACKEND=b12x`
and `NVFP4_BACKEND=b12x` are dead there. The wheel is pure Python (kernels JIT through CuTe DSL into
`$CACHE_DIR`, so only the first boot pays) and its dependencies are already in the image, so it is
mounted rather than built in:

```bash
./container/patches/b12x/fetch                              # once: pinned wheel, sha256-checked -> $CACHE_DIR/b12x/1.5.1/site
MOE_BACKEND=b12x ./qwen3.8-flash-next/run-fp4local          # any launcher: the mount follows the backend value
MXFP8_BACKEND=b12x ./qwen3.8-flash-next/run-fp4local         # b12x for the MXFP8 linears ONLY
MOE_BACKEND=b12x MXFP8_BACKEND=b12x ./qwen3.8-flash-next/run-fp4local
```

`B12X=auto` (default) mounts it whenever `MOE_BACKEND`, `NVFP4_BACKEND` or `MXFP8_BACKEND` is exactly `b12x`
(`flashinfer_b12x` is FlashInfer's own kernel and needs nothing); `B12X=1` forces the mount, `B12X=0`
refuses it. Not fetched → the launcher stops before docker and prints the `fetch` line.
**Images built on flashinfer-python ≥ 0.7.2 ship b12x themselves** (that wheel bundles b12x 1.5.0 and
installs a top-level `b12x`, flashinfer#5767). The main snapshot from `fe8f214` on is one. For those,
`auto` mounts nothing and needs no `fetch`, and prints `## b12x: the image ships its own`. The launcher
decides from the image's `ai.vllmcustom.flashinfer.version` label, via `docker image inspect` with no
container, and only when a backend asks for b12x. A missing label counts as "does not ship". The `.pth`
*appends* to `sys.path`, so a forced `B12X=1` mount on such an image loses to the image's copy, and the
launcher warns that it is inert. b12x's own tuning
knobs (`VLLM_B12X_MOE_FP4_FORCE_A16=1`, `B12X_*`) go through `ENV_EXTRA`. `auto` never picks the b12x
MoE and ranks the b12x linears late, so having it mounted changes nothing unless asked for. Measured
or not: `context/plans/06_b12x_kernels_tracker.md` (Plan 06).

Which value does what on this card, by what the checkpoint actually quantizes:

| Knob → flag | Value | Applies to | Notes |
|---|---|---|---|
| `MOE_BACKEND` → `--moe-backend` | `humming` | NVFP4 routed experts | Flash-Next default; the measured daily driver |
| | `b12x` | NVFP4 routed experts | needs the mount above; unmeasured here |
| | `flashinfer_b12x` | NVFP4 routed experts | in the image; excluded from vLLM's auto (SM121 guard) |
| | `marlin` | NVFP4 experts, W4A16 | Flash-Next + MTP died at draft load on the PR image |
| | `cutlass`, `flashinfer_cutlass` | NVFP4 experts, W4A4 | in auto's sm120 list, behind humming |
| `NVFP4_BACKEND` → `--linear-backend` | `cutlass` | NVFP4 dense linears (`qwen/run`, `nemotron/run`) | bench-fastest on sm120f |
| | `b12x` | MXFP8 linears (FP4-Local), NVFP4 / W4A16 linears, FP8 per-tensor or 128×128 block | **not** `ONLINE_FP8=1`'s dynamic per-channel FP8 (falls back to auto). **Global**: on FP4-Local with vision on it dies at boot — `ValueError: A16 requires stored K32 and N8` on the vision `linear_fc2` (K=4304); use `MXFP8_BACKEND`, or `VISION=0` |
| | `flashinfer_b12x`, `flashinfer_cudnn`, `marlin` | NVFP4 dense linears | see § A/B-testing below |
| `MXFP8_BACKEND` → `--kernel-config {"linear_backend_per_quant":{"mxfp8":…}}` | `b12x` | MXFP8 linears **only** (FP4-Local: GDN, attention, indexer, shared experts, vision attention) | the way to b12x on FP4-Local with vision on; boot log says `Applied linear backend override for 'mxfp8'` |
| | *(empty)* | — | right for `Qwen3.8-Flash-Next-NVFP4`: its dense layers are BF16 (or online FP8), so there is nothing for an NVFP4/MXFP8 kernel to do |

### Why not newer (as of 2026-10-15)

| candidate | status | blocker |
|---|---|---|
| torch 2.14.0 (2026-08-26) | released, **and the main snapshot now runs it** | still not a blocker-free choice for the *release* build: no tagged vLLM pins it (v0.29.0 wants 2.13.0), so `VLLM_REF=v0.29.0` keeps 2.13.0 and only `VLLM_REF=main` moves. `main` took it in vllm#52183 on 2026-10-14, which is why the snapshot carries its own torch pins at all |
| FlashInfer 0.6.18.post1 (2026-09-04), 0.7.0 (2026-09-21), 0.7.1 (2026-10-12), 0.7.2 (2026-10-15), 0.7.2.post1 (2026-10-23) | released | vLLM's wheel hard-pins `flashinfer-python==X`; v0.29.0 wants 0.6.18 (`main` is on 0.7.2.post1 since vllm#63466, and the snapshot follows it) |
| CUDA 13.3.1 | image published; driver 610.43.03 ≥ its 610.43.02 floor | not in torch's binary matrix (12.6/12.9/13.0/13.2), no FlashInfer/vLLM CI; 13.3+ nvcc changed its dry-run output (broke sccache upstream) |
| vLLM v0.30.0 | not tagged (2026-09-18: `v0.30.0rc2` is out, on a release branch) | when it is: `VLLM_REF=v0.30.0 FLASHINFER_REF=<its requirements/cuda.txt pin> PREFLIGHT_ONLY=1 ./container/build` first |

vLLM upstream still builds its own images on CUDA 13.0.3, so `CUDA_VERSION=13.0.3` is the
conservative fallback if 13.2.1 misbehaves (it produces the separate `cu1303-sm120` tag).

### sm120-only: what the build actually emits

`TORCH_CUDA_ARCH_LIST=12.0` is honoured by torch, FlashInfer (`12.0f`) and vLLM's own
kernels, but **not** by the vllm-flash-attention sub-build that vLLM's CMake fetches and
compiles inside the vllm stage. Measured on the cu1303 image with `./container/archs`:

| extension | upstream result on a 12.0-only build | fix |
|---|---|---|
| `_vllm_fa2_C` (FA2) | 76 kernels as **sm_80 SASS + PTX**, no sm_120 — ran only via driver PTX JIT | built for the requested archs (sm_120 native) |
| `_vllm_fa3_C` (FA3, Hopper-only) | 192 kernels, 818 MB, as **sm_75** (empty arch list → nvcc default) — unusable on Blackwell | not built; empty stub target keeps `setup.py` happy |

The patch is `container/patches/vllm-flash-attn-arch.py`, hooked in as the FetchContent
`PATCH_COMMAND` by the Dockerfile (vllm-build stage). It asserts each edit matches exactly
once, so a vLLM bump that moves those lines fails at that step rather than silently
reverting. FA3 is never selectable on sm120 (`flash_attn_interface.py` try/excepts the
import), so nothing usable is lost; the vllm stage drops ~260 of its ~400 CUDA compile
units. Verify any build with:

```bash
./container/archs                       # every .so should say sm_120 only, except the +PTX kernels
                                        # in _C / _moe_C: Marlin (sm_80/90; all of its GEMM kernels
                                        # from 708fea5, vllm#65540), one CUTLASS int8 (sm_89) and
                                        # Hadamard (sm_90). Also one spare sm_103a GDN kernel from
                                        # 708fea5 (vllm#69135)
```

## Trying other CUDA / versions

Everything is a build-arg; the CUDA version becomes part of the tag so variants
coexist:

```bash
CUDA_VERSION=13.3.1 ./container/build               # -> iphands/vllm-blackwell:cu1331-sm120 (untested upstream)
CUDA_VERSION=13.0.3 ./container/build               # -> iphands/vllm-blackwell:cu1303-sm120 (vLLM's own CI toolkit)
VLLM_REF=v0.25.1 TORCH_REF=v2.11.0 FLASHINFER_REF=v0.6.13 ./container/build
```

Then run a specific variant and benchmark it:

```bash
IMAGE_TAG=cu1303-sm120 ./qwen/run ./models/vllm/Qwen3.6-27B
./bench/bench cu1303-flashinfer
```

## A/B-testing backends (runtime, no rebuild)

Backends and the main perf knobs are runtime env on `./qwen/run`:

```bash
ATTN_BACKEND=flashinfer ./qwen/run ./models/vllm/Qwen3.6-27B   # default (correct for Qwen3.5)
ATTN_BACKEND=triton     ./qwen/run ./models/vllm/Qwen3.6-27B
MOE_BACKEND=flashinfer_b12x ./qwen/run ./models/vllm/Qwen3.5-122B-A10B-NVFP4  # SM12x fused MoE (opt-in)
MOE_BACKEND=b12x        ./qwen/run ./models/vllm/Qwen3.5-122B-A10B-NVFP4   # b12x MoE (needs ./container/patches/b12x/fetch once)
NVFP4_BACKEND=b12x      ./qwen/run ./models/vllm/Qwen3.5-122B-A10B-NVFP4   # b12x NVFP4 GEMM (same mount)
NVFP4_BACKEND=cutlass   ./qwen/run ./models/vllm/Qwen3.5-122B-A10B-NVFP4   # NVFP4 GEMM kernel
SPEC_TOKENS=3           ./qwen/run ./models/vllm/Qwen3.5-122B-A10B-NVFP4   # MTP tokens (default 2)
CUDAGRAPH_MODE=FULL_AND_PIECEWISE ./qwen/run ./models/vllm/Qwen3.5-122B-A10B-NVFP4  # full CUDA graphs
FLASHINFER_AUTOTUNE=1   ./qwen/run ./models/vllm/Qwen3.5-122B-A10B-NVFP4   # autotune during warmup
MAX_BATCHED_TOKENS=32768 ./qwen/run ./models/vllm/Qwen3.6-27B  # faster long-context prefill (default 8192)
EXTRA_ARGS="--max-num-seqs 8" ./qwen/run ./models/vllm/Qwen3.6-27B
```

Benchmark each with a distinct label; rows accumulate in `bench/bench-results.md`:

```bash
./bench/bench cu1303-flashinfer
./bench/bench cu1303-cutlass-mtp2
```

## Performance tuning (sm120, single GPU)

Optimizing **single-stream decode tok/s** on one RTX PRO 6000. Distilled from the
`vendor/rtx6kpro` community wiki (ignore its multi-GPU/NVLink/NCCL/DCP advice — we
have one card).

**Already optimal in `./qwen/run` / `./container/build` (leave alone):**
- **sm120f compile** (`FLASHINFER_CUDA_ARCH_LIST=12.0f`) — *the* critical NVFP4 fix;
  enables the `cvt.rn.satfinite.e2m1x2.f32` FP4 PTX path. Without `f`, NVFP4 is slower
  than int4.
- **MTP=2** speculative decoding (+50–55% decode, ~89% accept) — the single biggest
  decode lever.
- **FP8 KV cache**, prefix caching, chunked prefill, async scheduling, CUDA graphs
  (`--no-enforce-eager`), `--language-model-only` (kills a ~12s vision TTFT spike).
- **flashinfer attention** — correct for Qwen3.5 (hybrid GDN/full attn). `TRITON_MLA`
  is only for MLA models (Kimi/GLM), not this one.

**Worth A/B testing (decode levers):**
- `MOE_BACKEND=flashinfer_b12x` — FlashInfer's CuTe DSL fused MoE built specifically
  for SM12x (RTX PRO 6000 / DGX Spark). vLLM *deliberately excludes it from
  auto-selection* (pending an upstream CUTLASS SM121 guard fix), so it never runs
  unless opted into — potentially the biggest untested decode lever for a 122B MoE.
- `NVFP4_BACKEND` — vLLM's NVFP4 GEMM kernel. `cutlass` (internal sm120f) is the
  fastest per the wiki; `flashinfer-cudnn` is the *safest* (sidesteps a FlashInfer
  CUTLASS FP4 race condition that silently NaNs); `marlin` is a W4A16 fallback if FP4
  GEMM ever produces garbage; `flashinfer-b12x` is the same SM12x CuTe DSL kernel for
  dense GEMM. Empty = vLLM auto. (All passed as `--linear-backend`. The old
  `VLLM_NVFP4_GEMM_BACKEND` env was deprecated in v0.23 and is gone from `vllm/envs.py`
  as of v0.27.0, which also promoted `flashinfer_b12x` into the flag's own choices.)
- `SPEC_TOKENS` — MTP=2 is the safe sweet spot; MTP=3 *may* add a bit for single
  streams (its instability is a long-context/high-concurrency problem). Watch the logs
  for `probability tensor contains inf/nan` → back off to `flashinfer-cudnn` or MTP=2.
- `CUDAGRAPH_MODE=FULL_AND_PIECEWISE` — full CUDA graphs for small-batch decode
  (exactly this workload) instead of piecewise-only.
- `FLASHINFER_AUTOTUNE=1` — FlashInfer kernel autotuning during warmup. On the main snapshot
  (`fe8f214`) this is already on: `-O1` and up set `enable_flashinfer_autotune=True`
  (`vllm/config/vllm.py:287`), the default is `-O2`, and every boot logs `Autotuning process starts`.
  So the knob changes nothing there.
- `MAX_BATCHED_TOKENS` — 16384/32768 speeds long-context prefill/TTFT (decode
  unaffected; default 8192).
- `MARLIN_ATOMIC_ADD` (Flash-Next launchers) → `VLLM_MARLIN_USE_ATOMIC_ADD`: Marlin GEMMs with
  n < 2048 and k ≥ 2048 reduce split-K partials with atomicAdd. **On by default in `run-fp4local`
  since 2026-11-04** (owner decision; `run` keeps 0, unmeasured there). The A/B
  (`scripts/flashnext-marlin-atomic-ab`, 4 runs per arm) was within noise on code and long and
  inconclusive on short; see `context/distilled.md`. Outputs are not bitwise reproducible with it on.
  `MARLIN_ATOMIC_ADD=0` restores vLLM's default. Measured on `ae525e9`. From `708fea5` Marlin has no
  native sm_120 kernels (vllm#65540), so re-measure before relying on it.

`VLLM_LOG_STATS_INTERVAL=1` is on by default so each run prints live tok/s + MTP
acceptance for comparison.

**Automated sweep:** `./bench/bench-wrapper` runs the whole matrix for you — it restarts
vLLM per config, warms up (mandelbrot prompt), measures (primes prompt), and prints a
table of **CAP(W)** / TTFT / prefill / **TG (token-gen) tok/s**, appending to
`bench/bench-wrapper-results.md`. It also writes a long-term `bench/bench-results.jsonl` (one
record per run, written by `bench/lib/measure.py`) that includes the **GPU0 power cap**
(read — never set — via `nvidia-smi`) plus the image tag and vLLM version, so old rows
stay comparable across rebuilds. Config lines are
`<name> <NVFP4_BACKEND|-> <SPEC_TOKENS> [MOE_BACKEND|-]` (the MoE column is optional).
Measured requests set `ignore_eos`, so TG always covers exactly `GEN_TOKENS` tokens.
Each config is a full 122B reload (minutes), so the default 8-config sweep is
long; trim via the `CONFIGS` env. Example:

```bash
./bench/bench-wrapper /mnt/noir/scratch/ai/llm/models/vllm/Qwen3.5-122B-A10B-NVFP4
RUNS=3 ./bench/bench-wrapper            # 3 measured runs/config, median TG
```

**Large-context decode (`./bench/bench-context`):** `bench/bench-wrapper` only exercises ~1k
context, so it shows best-case decode. `bench-context` characterizes **TG vs. context
depth** — the number that actually drops as the KV cache fills — two ways, per backend:
- **convo**: a realistic 3-turn chat — (1) Bash prime sieve, (2) port to Python, (3) a
  static "summarize this Quake II source" turn that injects ~100k tokens of real C code
  (history is resent each turn, exercising prefix caching). Turn 3 is the big-context
  measurement. **Generate that turn first** with `./bench/make-test-convo` (reads
  `vendor/yquake2` → `bench/data/test-convo.json`); if it's missing, bench/bench-context warns and
  skips turn 3.
- **pad**: prompts padded to exact `PAD_SIZES` (default `8192 32768 65536 131072`),
  short generation — a clean, repeatable decode-vs-context curve to compare backends at
  the same depth.

```bash
./bench/make-test-convo                                 # build the ~100k-token quake2 turn (once)
QUAKE_TOKEN_BUDGET=150000 ./bench/make-test-convo       # bigger turn (default 120k budget ≈ 104k real)
./bench/bench-context                                   # ALL permutations (default): {auto,cutlass,cudnn,marlin} × MTP{0,1,2} + b12x
PAD_SIZES="8192 32768" CONFIGS=$'cutlass cutlass 2' ./bench/bench-context   # quick single-backend subset
```

By default `./bench/bench-context` (no args) runs the **full 14-config matrix** — every NVFP4
backend × MTP {0,1,2} plus the SM12x b12x GEMM/MoE opt-ins, each a full reload +
3-turn convo + pad-to-128k. Budget **hours**; trim with `CONFIGS=…` / `PAD_SIZES=…`
for a faster pass. Config lines take the same optional 4th MoE-backend column as
bench-wrapper.

The generator is deterministic (sorted files) so turn 3 is byte-identical across
backends — a fair A/B at the same large context. Its `approx_tokens` is a chars/token
estimate (default 2.3 chars/token, measured on this C corpus — the old 3.6 default
made a 120k budget tokenize to ~190k, so regenerate `bench/data/test-convo.json` if yours
predates that); the **real** depth is the `context_tokens` bench-context reports for
the `quake2` turn — tune `QUAKE_TOKEN_BUDGET` from that.

Rows land in `bench/bench-context-results.md` (tables) and `bench/bench-results.jsonl` (with
`mode=convo|pad`, `turn_label`, `context_tokens`, `cached_tokens`, `answer_ttft_ms`,
the watt cap, and image/vLLM-version provenance). Caveats: **MTP can crash at long
context** (a failed turn is recorded and the run continues — use a `mtp0` row for a
clean number); the 128k `pad` probe needs the KV cache to fit in VRAM (an OOM probe is
recorded, not fatal); and in `convo` mode read **TG**, not TTFT (prefix caching).

> **Historic-data caveat:** jsonl rows written before 2026-07 with `ttft_ms: 0.0` are
> invalid — the old clients only detected `content` deltas, but the qwen3 reasoning
> parser streams `reasoning_content` first, so TTFT never fired and the whole prefill
> was counted as generation time. All pad rows and any all-thinking convo turns
> understate TG badly (e.g. at 131k the recorded 7.47 tok/s is mostly prefill).
> Re-run the sweeps for trustworthy TG-vs-depth curves.

### Host tuning (outside the container)
- Set persistence and the max power limit — a root operation, and this project uses no `sudo`, so:
  `su -c "nvidia-smi -pm 1"` then `su -c "nvidia-smi -pl <max>"`.
  Note: single-stream **decode is memory-bandwidth-bound and memory clock is
  power-limit-invariant** on these SKUs, so this mostly helps prefill/TTFT — don't
  expect decode gains.
- CPU: `governor=performance`, `vm.swappiness=0`, `kernel.numa_balancing=0`.
- GRUB `pcie_aspm=off pcie_port_pm=off` — avoids PCIe "Surprise Link Down" lockups
  under sustained load.

### Version notes (Tier 3, investigated)
The v0.27.0 bump was taken for architecture support, not decode throughput: it lands
native `DiffusionGemmaForBlockDiffusion` (unblocking `./qwen/run-diffusiongemma`) plus
`LagunaForCausalLM` / `DFlashLagunaForCausalLM`. Decode-wise the earlier pinned set was
already fine — flashinfer has carried the sm120f FP4 module since 0.6.12 (PR #2650).

A further bump is not free: it drags torch and flashinfer with it (0.27.0 moved torch
2.11.0 → 2.13.0), which invalidates the `torch-build` layer and most of ccache, so
budget a full multi-hour rebuild rather than an incremental one. Read the target tag's
`requirements/cuda.txt` first and move `TORCH_REF`/`FLASHINFER_REF` in `./container/build` to match.

`MuseGlimmer` still has no native implementation as of v0.27.0, so three shims are
required, all runtime — no rebuild:

- `muse/patches/muse-embed-norm/sitecustomize.py` hosts five shims (one `sitecustomize` per
  `PYTHONPATH`, so they share a file). Two matter most: it restores the embedding RMSNorm the
  Transformers fallback drops, and it repairs EAGLE3 aux hidden-state capture — vLLM's
  Transformers backend advertises the interface but silently captures nothing on this model,
  which kills the server on `assert isinstance(model_output, tuple)` the moment
  speculation is on. It also reshapes the drafter's config, since `--hf-overrides`
  cannot reach a draft config (dict overrides are target-only by design).
- `muse/run`'s `--hf-overrides` supplies `text_config.logit_scale` and hoists
  `layer_types`/`sliding_window`.
- `muse/patches/muse-dflash/muse_dflash.py` registers a drafter class for
  `Muse-Glimmer-30B-assistant`; vLLM 0.27.1 supports the `dflash` *method* but has no
  architecture for this checkpoint. It is a thin subclass of vLLM's own
  `DFlashQwen3ForCausalLM` — after renaming the two `encoder.*` tensors, the checkpoint's
  key set is structurally identical to `Qwen3.6-27B-DFlash`.

Check the drafter with `./scripts/muse-spec-check` (greedy parity + acceptance rate +
tok/s), and the parsers with `./scripts/muse-e2e`.

## Preflight — fail fast on an incompatible version set

vLLM pins torch/flashinfer as a matched set and bakes
`Requires-Dist: flashinfer-python==X` into its wheel, so bumping
`FLASHINFER_REF` on its own produces a build that **cannot finish** — and the
failure only surfaces in the very last stage, at
`uv pip install /wheels/*.whl`, i.e. after flashinfer's ~35 min AOT recompile
and vLLM's 404 CUDA targets:

```
× No solution found when resolving dependencies:
╰─▶ Because vllm>=0.27.1 depends on flashinfer-python==0.6.16.post3
    and you require flashinfer-python==0.6.17, ... unsatisfiable.
```

`./container/build` now runs `container/preflight` first, which compares every pin against
the target vLLM's `requirements/cuda.txt` and confirms the `flashinfer-cubin`
wheel is actually published. It runs **entirely on the host** — it never invokes
`docker build`, so it cannot invalidate a layer. Run that way it is also offline-safe
(`PREFLIGHT_OFFLINE=1` skips the index lookup); note that going through
`./container/build` is *not* — since Plan 01 T5 the build proves the docker socket answers
and that every path it will write is writable **before** it does anything, and it does that
on the way to preflight too. So `PREFLIGHT_ONLY=1 ./container/build` needs dockerd up,
while `./container/preflight` on its own never does.

```bash
PREFLIGHT_ONLY=1 ./container/build                      # sync + check, then stop
VLLM_REF=v0.28.0 PREFLIGHT_ONLY=1 ./container/build     # "would this vLLM work with my pins?"
ALLOW_VERSION_MISMATCH=1 ./container/build              # build the untested combination anyway
PREFLIGHT_OFFLINE=1 ./container/build                   # skip the wheel-index lookup
```

The second form is the useful one when a new release lands: it answers whether a
vLLM bump needs `TORCH_REF`/`FLASHINFER_REF` moved with it, in about a second and
without touching the cache.

Note what preflight can and can't tell you. A `flashinfer-python` mismatch is a
hard resolver failure. A **`torch` mismatch is not** — `use_existing_torch.py`
strips that pin so the source build is used, so nothing in the build will ever
complain; it just means vLLM was compiled against a torch upstream never tested.
Preflight flags it precisely because the build won't.

## Caching — why builds aren't from scratch every time

- **Source** lives in `$BUILD_DIR/src/{pytorch,flashinfer,vllm}` (default
  `/mnt/noir/scratch/ai/vllm/build`). `./container/build` only `git fetch` + `checkout`s
  the pinned ref — **no re-clone**. Patch or `git checkout` in place to iterate.
  `docker build` gets rsync'd copies of those trees without `.git`, in `$CTX_DIR`
  (default `$BUILD_DIR/ctx`), not the trees themselves. See the `.git` bullet below.
- **Compiler cache**: the container/Dockerfile uses BuildKit `--mount=type=cache` for
  ccache + uv. This is the supported alternative to host bind mounts (Docker
  forbids arbitrary host bind mounts inside `RUN`), so a small source change
  re-links in minutes instead of recompiling. **It persists only if BuildKit's GC
  lets it.** The docker driver's default rule #0 puts every cache mount, build
  context and git checkout under one 48 h / 12.1 GiB budget (`docker buildx inspect`).
  Anything unused for 48 h is deleted once they're over that budget. On 2026-09-27 the
  ccache mount was 302 MB despite `CCACHE_MAXSIZE=40G`, and the uv mount was 12.7 MB. A vLLM
  bump then recompiled FA2 (~6 min) and re-downloaded 187 packages (65 s instead of
  15 s), for 13.5 min where ~5 would do. For **that** eviction the fix is `su -c "$PWD/container/gc-setup"`
  — and only for that: it is a cache-GC remedy, not a remedy for a socket permission error, and it
  restarts docker, which stops running containers.
  It merges a GC policy into `/etc/docker/daemon.json` and keeps every other key (the
  nvidia default runtime lives in that file). It backs up the old file, checks the
  result, and asks before restarting docker. If docker doesn't come back, it restores
  the backup and restarts docker on the old config. The restart stops all containers,
  and the `--rm` ones are gone afterwards. `--rollback` puts back the newest backup.
  What the policy does:
  - **Cache mounts (ccache, uv):** eligible after 30 days unused, capped at 40 GB.
  - **Build contexts:** eligible after 30 days unused, capped at 10 GB. That's a separate
    rule on purpose: dockerd allows one value per filter key per rule. A rule listing
    both types stops dockerd from starting ("filters expect only one value"), and
    `dockerd --validate` doesn't catch it.
  - **Ages:** set as an `unused-for=720h` filter, not a `keepDuration` key. Current Docker
    docs show `keepDuration`, but dockerd 29.7.2 ignores it without an error, and no rule
    shows a `Keep Duration`. The script's final check looks for the durations.
  - **Whole build cache:** capped at 100 GB, shrinks to a 50 GB floor if free disk drops
    below 174 GB. Docker's defaults were ~80% / ~10% / ~20% of the disk. A build reuses
    ~42 GB, so keep the cap well above that, or GC evicts recent layers (torch = hours).
  - **Knobs:** `CACHE_MAX_GB`, `CACHE_FLOOR_GB`, `MIN_FREE_GB`, `MOUNTS_MAX_GB`,
    `MOUNTS_KEEP`, `CONTEXTS_MAX_GB`, `CONTEXTS_KEEP`. Re-run the script to change any of
    them.

  Check with `docker buildx inspect | sed -n '/rule#0/,$p'`: rule #0 should show 720h.
  daemon.json filters use a single `=`; buildkitd.toml uses `==`.
- **Runtime image in two install layers**: `vllm-openai` installs torch + flashinfer +
  torchaudio (+ flashinfer-cubin, torchvision) in one RUN, then the vLLM wheel in the
  next. Both bind-mount their wheels from the build stages instead of COPYing them. A vLLM
  bump reuses the first layer (~8.7 GB; flashinfer-cubin alone is 6.4 GB) and only
  installs and exports the second (~3.3 GB). The single install it replaced made every
  bump rewrite a 12.4 GB layer. `uv pip check` guards the two-step resolve.
- **Runtime caches** (HF downloads, `torch.compile`, FlashInfer JIT) bind-mount
  from `$CACHE_DIR` (default `/mnt/noir/scratch/ai/vllm/cache`) to
  `/home/ubuntu/.cache` in the container, so model loads and JIT compiles persist
  between `./qwen/run`s. The container serves as `--user 1000:1000` and the launcher
  creates that directory itself before mounting it, because dockerd would otherwise
  auto-create a missing bind source *as root*. As of Plan 01 T3 the image declares the
  identity too (`USER 1000:1000` plus `ENV HOME`/`CCACHE_DIR` in the runtime stage), so a
  hand-run `docker run` with none of the launcher's flags gets the same uid and the same
  cache paths instead of root — *live as soon as the image is rebuilt; until then the gate
  reports `SKIP(7b)` and the running image is still root by default*.
  Plan 01 T11 mounts the cache root **whole**. For eight tasks it mounted `$CACHE_DIR/uid-1000`
  instead (T1), which orphaned the 35 GiB already on disk behind a cold empty leaf. The suffix
  only pays for itself where several uids share one `$CACHE_DIR`; this is a single-user box, so
  it cost a quarter-million warm files and bought nothing. **That sharing property is gone with
  it**: two users pointing `$CACHE_DIR` at the same directory now contend for one tree and the
  first to boot owns it. Give each user their own `CACHE_DIR=` if that ever becomes real here.
  The launchers refuse to run **privileged** for the same reason — a root-run launcher
  creates the directory root-owned, and the serve, pinned to uid 1000, then dies `EACCES` on its
  first cache write.
  Every docker call goes through `${DOCKER[@]}`, which defaults to plain `docker` — `container/build`,
  the launchers and, since Plan 01 T6, `container/archs` too, which is the command the gate's arch
  check runs and which therefore carries no prefix of any kind. `container/push` is the one
  `container/` script still calling `docker` directly, which since Plan 02 is simply the same thing —
  `bench/` and `scripts/*` do it too, see § *Notes / caveats*. Probing first
  matters because a dead socket otherwise surfaces as `Image … not found` — which sends you to rebuild
  12 GB for a socket problem.
  `./container/build` follows the same contract now (Plan 01 T5): it refuses to run as root,
  checks that every path it will write is writable by *you* — the four source trees and the
  staged contexts, not just their parent — probes the socket, and only then starts. Order
  matters: a root-owned `$SRC_DIR` discovered at the `docker build` line means four
  `checkout --force`s already mutated trees that are hand-editable by design and cannot be
  recovered mid-checkout. Since Plan 02 this guard has **no escape hatch**: `ALLOW_ROOT` is deleted,
  and exporting it makes the next `./container/build` print a line saying it does nothing. The hatch never
  changed the damage — it only silenced the check, and the writes still landed root-owned.
  **"no sudo" is not "no privilege."** This repo runs `container/slice-setup` and `container/gc-setup`
  under `su -c`, so a privileged invocation is one password away, and `_writable` cannot catch it — it
  tests `-w`, which root satisfies by definition. That is precisely why the root refusal outlived the
  sudo removal. Where a remedy is printed, it is one you can run as yourself where such a fix exists;
  where none does the text says so and offers `su -c`, a `mv` aside, or a relocation — never a bare
  `chown` on a directory you do not own, and never `rm -rf` into a root-owned tree. Which is why the
  build refuses before it writes rather than after: a fix you cannot run is not a fix.
  `run-legacy` is the one launcher that serves as **root**, so it defaults to its own cache
  root, `/mnt/noir/scratch/ai/vllm/cache-legacy`: a root container writing into the shared tree
  would leave root-owned files that the ownership guard cannot see (it checks the leaf, which
  stays 1000-owned) and that break the *next* `./qwen/run` minutes into its boot. Since T11 mounts
  `$CACHE_DIR` whole, that contamination would land in the live cache itself — so the separate root
  is now the only thing keeping the two trees apart, which makes it load-bearing rather than tidy.
  It is also the only launcher whose uid is not overridable from the environment — it is a
  `--user 0:0` append, kept so the A/B against the model card stays a comparison of images
  rather than of uids.
- **The pre-split tree *is* the live tree now.** The six directories directly under `$CACHE_DIR`
  (`ccache`, `flashinfer`, `huggingface`, `torch`, `uv`, `vllm`) were written by root, because the
  containers ran as root before Plan 01. T1's `uid-1000` leaf orphaned them behind a cold empty
  directory; T11 mounted them again and one privileged `chown -R iphands:iphands` (a `sudo` run, as
  the host then allowed; the same job today is `su -c "chown -R 1000 -- $CACHE_DIR"`) took them back. They
  are the warm cache, and **deleting them costs every model family a cold boot** — HF metadata
  re-downloads and FlashInfer re-JITs, 20-60 min per family. Census re-taken 2026-10-13 after the
  chown:

  ```bash
  find "$CACHE_DIR" \! -user 1000 | wc -l          # 0 — every entry is uid 1000
  find "$CACHE_DIR" -type f -printf '%s\n' | awk '{n++; s+=$1} END {printf "%d files, %.2f GiB\n", n, s/1073741824}'
  #   205,953 files / 35.05 GiB across 244,892 entries, of which `vllm/torch_compile_cache` is
  #   242,825 files / 33.57 GiB — nearly the whole thing is one Inductor cache.
  ```

  Count it **without** `-maxdepth`: the same search capped at six levels reports 13027, which is
  19× low. `du -sh` is worse than useless on this mount — it did not return in over ten minutes,
  which is why every figure here comes from `find`. Gate step 7e walks this same tree, unbounded,
  in about 11 s.
  Two earlier versions of this paragraph are withdrawn, and appear here only to be retracted — they are
  history, not instructions. It used to say the tree was "abandoned… removing it needs `sudo rm -rf`":
  after the inversion that command deletes the live cache, so the sentence was a loaded foot-gun. It
  also pointed at `./container/cache-migrate` (T9), which copied
  the tree into the per-uid leaf; once the leaf is gone the script would duplicate 35 GiB into a
  directory nothing reads, and `chown` does the real job in one metadata pass with no data movement.
  The script is deleted. Its measured cost stands as history: 205,953 files / 35.05 GiB, counted in
  12 s by `find` where `du` never returned.

To inspect/relocate the ccache on disk, export it:
`docker buildx build ... --cache-to type=local,dest=$BUILD_DIR/ccache`.

### Two things deliberately kept *out* of the cache key

Both exist because they were causing full `torch → flashinfer → vllm` rebuilds
(~35 min of flashinfer AOT each) when nothing about the output had changed. The
stages are a chain, so anything that invalidates torch invalidates everything —
which is why flashinfer seemed to rebuild constantly when its own inputs were
untouched.

- **Build-speed knobs travel by secret mount.** `MAX_JOBS` / `NVCC_THREADS` are
  passed as `--secret id=buildjobs` and sourced inside each compile `RUN`, not as
  `ARG`/`ENV`. BuildKit excludes secret *contents* from the cache key, so
  retuning reuses the cached layers. This is correct, not just convenient: these
  knobs change how fast a build runs, never what it produces. Verified both ways
  — changing `MAX_JOBS` keeps layers `CACHED`, while a semantic change still
  invalidates. **Don't move them back into `ENV`.**
- **`.git` is excluded in the container/Dockerfile**, via `COPY --exclude=.git
  --exclude=**/.git` (needs the `dockerfile:1.7-labs` syntax on line 1), rather
  than by `.dockerignore` files inside the source trees. Two reasons: pytorch's
  `.dockerignore` is a symlink to `.gitignore`, which does *not* exclude `.git`,
  so 5.8 GB of git objects (72% of that context) sat in the `COPY` cache key and
  churned on every `git fetch`; and those trees get `git checkout --force`d, so
  any `.dockerignore` living in them is unversioned and clobberable. No stage
  needs git metadata, but **only because the version is forced explicitly** in
  each: `PYTORCH_BUILD_VERSION` for torch and `VLLM_VERSION_OVERRIDE` for vLLM.
  That second one is load-bearing — vLLM's version comes from setuptools-scm, so
  without it, excluding `.git` fails the build outright with *"setuptools-scm was
  unable to detect version for /src/vllm"*. Note the scoped
  `SETUPTOOLS_SCM_PRETEND_VERSION_FOR_VLLM` does **not** work: `setup.py` calls
  `get_version()` with no `dist_name`, so the `_FOR_VLLM` suffix has nothing to
  match. It sat in the container/Dockerfile doing nothing for as long as `.git` was present
  to cover for it.

  The `COPY` excludes only govern the layer. BuildKit still *transfers* each whole
  context first, and only the context's own `.dockerignore` filters that transfer.
  So every build, even a fully cached one, re-sent pytorch's 7.57 GB context (6.0 GB of
  it `.git`, 4.3 GB of that submodule history) over NFS, which took ~2 min.
  `./container/build` now rsyncs each tree minus `.git` into `$CTX_DIR` and passes those
  as the contexts: ~2.6 GB for all four instead of ~9.5 GB. The copies hold exactly the
  files the `COPY`s already took, so the cache keys don't change. `CTX_DIR=` turns
  staging off.

Note `docker build --check` reports `unknown flag: exclude` here. That is a false
alarm: the checker lints with a non-labs frontend (`dockerfile:1.8.1`) instead of
the `1.7-labs` the file declares. Real builds are unaffected.

## Memory-capped builds

The host has 125 GB and **no swap**, so an OOM during compilation isn't a build
failure — the kernel OOM-killer fires against the whole machine. Parallel `nvcc`
is what gets it there. Measured on the flashinfer AOT stage (3408 kernels, the
worst offender): 17 concurrent `cicc` held **82.3 GB** at one sample. A complete
build then measured a **89.8 GiB peak at 14 jobs = 6.4 GB/job**, so an unbounded
28-way build wants ~180 GB.

`./container/build` is capped at `BUILD_MEM_GB` (default 110G) by two independent layers:

- **Derived `MAX_JOBS`** — `BUILD_MEM_GB × MEM_HEADROOM_PCT / MEM_PER_JOB_GB`
  (defaults 80% and 6 GB), clamped to `nproc - 4`. On this box that's **14**
  jobs instead of 28: ~89 GiB at the measured rate against a 110 GiB cap. This
  is the prevention layer — no privileges, no setup. Setting `MAX_JOBS`
  explicitly bypasses the calculation entirely.
- **A cgroup ceiling** — `./container/build` passes `--cgroup-parent=vllmbuild.slice`, a
  systemd slice with `MemoryMax=110G`. That's the wall, where the OOM killer
  fires **scoped to that cgroup** — it kills an `nvcc`, not your desktop session
  or a running vLLM server. Containment, not prevention: hitting it still loses
  the build, just not the machine.

> **Why the headroom fraction, and why no `MemoryHigh`** — both learned the hard
> way, and both produce a build that runs overnight without finishing:
>
> Sizing jobs against the *whole* budget (`BUILD_MEM_GB / MEM_PER_JOB_GB`) makes
> predicted peak equal the cap by construction — 18 × 5 GB = 90 GB = the limit —
> so the build parks on the ceiling permanently. `MEM_HEADROOM_PCT=100`
> reproduces exactly that.
>
> `MemoryHigh` looks like the gentler knob (throttle before you kill) but here it
> is a **livelock**. `memory.high` throttles by forcing direct reclaim, which only
> degrades gracefully when something is reclaimable — page cache or swap. This
> build is 99.97% anonymous (90 GB anon vs 23 MB file cache) with no swap, so
> nothing can be evicted: the kernel burns itself scanning an anon LRU it can
> never free, and the only reclaimable memory left is the mapped text of
> `cicc`/`nvcc` themselves, which major-faults straight back in. Observed with
> `MemoryHigh=84G`: 397M `memory.high` events, 7.7B file refaults, 37M major
> faults, **3.3 GB/s of disk reads at ~0% user CPU**, and no forward progress —
> while `memory.max` and `oom_kill` both stayed at 0. `MemoryMax` alone fails
> fast instead of hanging forever.
>
> If a build ever crawls with high iowait, check this first:
>
> ```bash
> cat /sys/fs/cgroup/vllmbuild.slice/memory.events   # 'high' climbing = throttled
> grep -E '^(anon|file) ' /sys/fs/cgroup/vllmbuild.slice/memory.stat
> ```
>
> Adding swap would make both failure modes far less sharp — with anything to
> page out, overshoot degrades instead of livelocking or OOM-killing.

Install the slice once, as root:

```bash
su -c "$PWD/container/slice-setup"
```

Until you do, `./container/build` prints a warning and runs with `MAX_JOBS` as the only
limit — it never hard-fails on a missing slice. `docker buildx build` has no
`--memory` flag (that was classic-builder only), so `--cgroup-parent` is the
supported mechanism here; the BuildKit embedded in dockerd does honor it, and
`RUN` steps land in `/sys/fs/cgroup/vllmbuild.slice/buildkit/`.

> **Gotcha:** BuildKit *creates* the cgroup itself, uncapped, if the directory
> doesn't already exist — so pointing `--cgroup-parent` at a unit that was never
> `systemctl start`ed silently gives you no ceiling at all, while `systemctl show`
> still reports the configured 90G from the unit file. That's why `slice-setup`
> starts the slice, and why `./container/build` verifies live kernel state (`memory.max`)
> rather than asking systemd for the unit's configured value.
>
> **Why the name has no dash:** systemd reads `-` in a slice name as a hierarchy
> separator, so a `vllm-build.slice` silently nests under an implicit
> `vllm.slice` and lives at `/sys/fs/cgroup/vllm.slice/vllm-build.slice`. Since
> BuildKit treats `--cgroup-parent` as a literal path, the dashed name would send
> it to a *different*, uncapped cgroup. `vllmbuild.slice` is top-level, so the
> unit name and the path component match. Both scripts resolve the path from
> `systemctl show -p ControlGroup` anyway, so a rename stays correct.
>
> To confirm the cap is genuinely live:
>
> ```bash
> cat /sys/fs/cgroup/vllmbuild.slice/memory.max   # a number, not "max"
> ```

To retune, re-run both with a new budget — they read the same env var:

```bash
BUILD_MEM_GB=64 su -c "$PWD/container/slice-setup"   # move the hard ceiling
BUILD_MEM_GB=64 ./container/build                            # and the derived MAX_JOBS
```

> **Leave `NVCC_THREADS=1` alone.** vLLM's `setup.py` (`compute_num_jobs()`)
> computes its ninja parallelism as `max(1, MAX_JOBS // NVCC_THREADS)`. At the
> old `NVCC_THREADS=8`, a `MAX_JOBS` of 14 floored to **`ninja -j 1`** — the
> vllm-build stage compiled its 404 CUDA targets one at a time at ~3% CPU, while
> torch and flashinfer (which use `MAX_JOBS` directly) looked perfectly healthy.
> Since `nvcc -t` only parallelises across arch targets and we build the single
> `12.0` target, raising it buys nothing and silently divides this stage's
> throughput. If vllm-build ever looks idle, check first:
>
> ```bash
> ps -eo args | grep -oE 'ninja -j *[0-9]+'   # want -j MAX_JOBS, not -j 1
> ```

`MEM_PER_JOB_GB=6` comes from a completed build: 89.8 GiB peak ÷ 14 jobs =
6.4 GB/job. Don't tune it from an average sampled mid-build — an earlier 4.9 GB
average was taken during a light stretch of flashinfer's AOT stage and
underestimated by 30%, because per-kernel demand varies enormously.

**`BUILD_MEM_GB` moves two things at once.** It sets the cgroup ceiling *and*
feeds `MAX_JOBS`, so raising it alone buys no headroom — the extra budget is
immediately spent on more jobs (110G with the old 5 GB/job gives 17 jobs ≈
108 GiB, right back at the wall). Move `MEM_PER_JOB_GB` with it.
After a full build
read the real high-water mark and adjust:

```bash
cat /sys/fs/cgroup/vllmbuild.slice/memory.peak
```

If peak lands well under the budget, lower `MEM_PER_JOB_GB` to buy back
parallelism; if it brushes the ceiling, raise it.

## Notes / caveats

- **First build compiles PyTorch from source** — expect hours. ccache makes
  subsequent builds fast. `MAX_JOBS` is derived from `BUILD_MEM_GB` rather than
  hardcoded — see [Memory-capped builds](#memory-capped-builds) to trade compile
  parallelism against peak RAM.
- **Build state is on NFS** (`/mnt/noir/scratch`) by request; compile I/O is
  slower than local NVMe, mitigated by the ccache mount. Override with
  `BUILD_DIR=/some/local/path ./container/build`.
- The CUDA **devel** toolkit is kept in the final image because FlashInfer
  JIT-compiles kernels for sm_120 at runtime and needs `nvcc`.
- Only **GPU 0** (the RTX PRO 6000) is exposed to the container; the RTX 4060 is
  never used.
- `./container/push` needs `docker login` first (Docker Hub namespace `iphands`). It pushes
  four tags — two moving, two pinned:

  | Tag | Meaning |
  |---|---|
  | `cu1321-sm120` | newest build of this CUDA variant |
  | `cu1321-sm120-vllm0.29.0` | pinned to the vLLM version |
  | `cu1321-sm120-vllm0.29.0-d6d029f` | pinned to vLLM version *and* build commit |
  | `latest` | newest build of anything (only pushed when it is the image being pushed) |
  | `cu1321-sm120-main[-vllm<next>.dev<date>-g<sha7>[-<build commit>]]` | a `VLLM_REF=main` snapshot, pushed by a plain `./container/push` right after its build (or `TAG=cu1321-sm120-main`); never `:latest` |

  The versions come from the image's own OCI labels (`ai.vllmcustom.*`, stamped
  by the container/Dockerfile), never re-declared in `./container/push` — so a tag cannot claim a
  version the image doesn't contain. `docker image inspect -f
  '{{json .Config.Labels}}' iphands/vllm-blackwell:latest` shows the full set.
  `PUSH_DRY_RUN=1 ./container/push` prints the tags without publishing. Images built before
  labels existed are rejected with a message rather than pushed under a guessed
  tag.
- **`docker exec` lands you as uid 1000, and only `~/.cache` is yours to keep.** The launchers already
  pass `--user 1000:1000`, `-e HOME=/home/ubuntu` and `--rm`, so `docker exec -it vllm bash` is uid 1000
  with a working `HOME` *today* — no rebuild needed, because that `HOME` comes from the launcher flag and
  not from the image (the image gets its own `USER`/`ENV HOME` when it is next rebuilt; until then a
  **hand-run** `docker run` still lands root). Only `/home/ubuntu/.cache` is a host bind mount, so that is
  the one path that outlives the container: `~/.local` and `/opt/venv` are the container layer and are
  gone when it exits, and a plain `pip install` now fails `EACCES` on `/opt/venv` where it used to write
  root-owned files. Need a package ad hoc: `docker exec -u root …`. Need it properly: the Dockerfile.
  `run-legacy` is the exception — it appends `--user 0:0`, so `exec` there is still root.
- **`bench/` and `scripts/` still call bare `docker`.** `bench/_bench-lib.sh`, `bench/bench-wrapper`,
  `bench/bench-context` and the `scripts/*` that shell out (plus `container/push`) use plain `docker` for
  `logs`, `ps`, `rm`, `inspect` — and none of them reads `DOCKER`, so `DOCKER=` does nothing for
  them. They write no host files, so the run-as-uid-1000 contract above does not apply; what breaks is
  the error
  reporting. When the socket is unreachable a failed boot prints `NOT READY` with an **empty**
  `crash-*.log`, because the denial goes to stderr and the redirect still creates the file. Since
  Plan 02 they need no special handling at all: they call plain `docker`, exactly like every other
  script now does, so they work precisely when the rest of the project works — and a `sudo` prefix
  would no longer help even if one were installed. Routing them through `${DOCKER[@]}` would only buy
  the crash-log error reporting, and stays a follow-up. `container/gc-setup` is deliberately
  excluded — it edits `/etc/docker/daemon.json` and is meant to run under `su -c`.
