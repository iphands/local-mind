# basalt — Basalt in a container, on :8700

[Basalt](https://github.com/jesdga95/basalt) (a local inference engine, first for
**Qwen3.8-Flash-Next**) built from a pinned commit in our own image for the RTX PRO 6000 Blackwell
(sm_120), and launchers that serve a `.basalt` pack on `:8700` with an OpenAI- and
Anthropic-compatible API: `./run-qwen3.8-flash-next` for Flash-Next,
`./run-inkling2-mini` for Thinking Machines Lab's **Inkling 2 Mini**, `./run-deepseek-v4.1-flash` for **DeepSeek-V4.1-Flash**,
`./run-mistral5-nano` for **Mistral 5 Nano Preview**, `./run-muse-glimmer1.5-30b` for Meta's **Muse Glimmer 1.5**, `./run-hy4.1-flash` for
Tencent's **Hy4.1-flash**, and `./run-two` for Muse and Qwen4-35B-A3B side by side on one card.

Engine flags are per model, so each launcher takes only its own model's packs and says so
when handed the wrong one. `.ninfer` artifacts (for example the QUASAR 27B) belong in `../ninfer`.

**Status (2026-12-28):** pinned to Basalt `main` at `d73479e` (the v0.12.0 tag and two commits of community results; Plan 39), 1145 commits past
v0.11.0: Hy4.1-flash, LoRA adapters, a fix for a Mistral 5 Nano crash on long prompts, faster Qwen4. No flag the launchers pass is gone; the
image no longer holds Qwen3.6-35B-A3B, which upstream calls deprecated. Both patches re-fitted. Tag: `iphands/basalt-blackwell:cu1343-sm120-d73479e`.
The previous image is the rollback: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-14a54d7 ./run-mistral5-nano`.

**Before that (2026-12-22):** pinned to Basalt v0.11.0 (`14a54d7`; Plan 37), 402 commits past `313e289`. No flag removed; both
patches apply unchanged. Built as `iphands/basalt-blackwell:cu1343-sm120-14a54d7`. New in the web console: a
config editor that needs no API key on a private network. It writes only a `--config` file, and the launchers pass none.
The previous image is the rollback: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-313e289 ./run-two`.

**Packs (2026-12-23):** the packs of `./run-qwen3.8-flash-next`, `./run-inkling2-mini` and `./run-deepseek-v4.1-flash` are not on disk (the
owner removed them); the launchers are kept and say `pack not found` until a pack is back or `PACK=<path>` names one.
`./run-hy4-flash` was removed with its pack (Plan 38); the notes on older images below still name it. `./run-hy4.1-flash` (Plan 40) takes its place.

**Before that (2026-12-20):** pinned to Basalt `main` at `313e289` (v0.10.0 and 278 commits; Plan 36). No flag removed
(`--kv-disk` and `--diag-tensor-link` added); both patches re-fitted for context alone (upstream moved the POSIX `DirectFile`
into `direct_file_posix.cpp`). Built as `iphands/basalt-blackwell:cu1343-sm120-313e289`; the model-free gate passes on it.

**Before that (2026-12-19):** pinned to Basalt `main` at `ae6bfba` (the v0.10.0 tag and two commits; Plan 31 T5). No flag
removed; both patches apply unchanged. Built as `iphands/basalt-blackwell:cu1343-sm120-ae6bfba` (`--version` `v0.10.0`).

**Before that (2026-12-18, later):** pinned to Basalt `main` at `0a44663` (v0.9.0 and 45 commits; the code ones mostly Mistral 5 speed and
tool-call fixes; Plan 31 T4), built as `iphands/basalt-blackwell:cu1343-sm120-0a44663`. Both patches fit unchanged. The
model-free gate passes on the image, `server env ok` included. The engine still prints `v0.9.0` for `--version`. The v0.9.0
image is the rollback: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-e013a79 ./run-mistral5-nano`.

**Before that (2026-12-18):** built on Basalt v0.9.0 (`e013a79`, `iphands/basalt-blackwell:cu1343-sm120-e013a79`,
Plan 31) with patches `0001` and `0003`, each re-fitted for one line of the new tree. The model-free gate passes on the
image, `server env ok` included. `./run-mistral5-nano` served four hours of agent traffic on it (Plan 32 T3).

**Before that (2026-12-16):** built on Basalt v0.8.0 (`bb70ebe`, `iphands/basalt-blackwell:cu1343-sm120-bb70ebe`,
Plan 29) with patches `0001` (unchanged) and `0003` (its test half re-fitted for this pin); the server's venv is made
by the build from upstream's `uv.lock`. The model-free gate passes on the image, `server env ok` included.
`./run-deepseek-v4.1-flash` (Plan 30) loads DeepSeek-V4.1-Flash on it; that boot's prompts were slowed by Engram reads from NFS. No other
launcher's boot is recorded on it yet. The v0.7.3 image `cu1343-sm120-fc721de` is the rollback:
`IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-fc721de ./run-qwen4-35b-a3b`.

**Before that (2026-12-12):** built on Basalt v0.7.3 (`fc721de`, `iphands/basalt-blackwell:cu1343-sm120-fc721de`,
Plan 28) with patches `0001` (unchanged) and `0003` (re-fitted for this pin). The model-free gate passes on the
image, and **Qwen4-35B-A3B loads on it** (`./run-qwen4-35b-a3b`, 2026-12-12: 30.6 GiB from NFS in file order in 30.7 s,
the n-gram table now part of the same pass, MTP drafting); no finished request had been read when this was
written. The owner reports `scripts/loader-test` passing on the card. The other launchers have not been booted
on it. The v0.7.1 image `cu1343-sm120-7f065b4` is the rollback:
`IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-7f065b4 ./run-qwen4-35b-a3b`.

**Before that (2026-12-07):** built on Basalt v0.7.1 (`7f065b4`, `iphands/basalt-blackwell:cu1343-sm120-7f065b4`,
Plan 26) with patches `0001` and `0003`. **Qwen4-35B-A3B served on it** from 2026-12-07 to 2026-12-12
(`./run-qwen4-35b-a3b`, MTP drafting, the pack read from NFS in file order: 21.3 GB of weights in 48 s). The other
launchers were not booted on it.

**Earlier (2026-12-05):** built on Basalt v0.7.0 (`bf55f01`, `iphands/basalt-blackwell:cu1343-sm120-bf55f01`,
Plan 24) with the buffered-io patch only. The model-free gate passes on the image; **Qwen4-35B-A3B serves
on it** with the pack published on 2026-12-05 (`./run-qwen4-35b-a3b`: loaded in 15.0 s, every expert on the card,
DFlash 2 drafting). That pack does not load on any older image here (`lacks … hc8 section`). The other
launchers have not been booted on it. The `fb5945a` image (Plan 21) is the rollback, with the pack before
2026-12-05 only: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-fb5945a ./run-qwen4-35b-a3b`.

**Before that (2026-12-04):** Basalt `main` at `fb5945a` (`iphands/basalt-blackwell:cu1343-sm120-fb5945a`,
Plan 21), an unreleased commit, for the first Qwen4-35B-A3B pack, with our held-fence patch from that day's
second build. The v0.6.2 image is the rollback for the other models:
`IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-9085245 ./run-inkling2-mini`.

**Before that (2026-12-02):** Basalt v0.6.2 (`iphands/basalt-blackwell:cu1343-sm120-9085245`,
Plan 19) with our buffered-io patch, which fits this release as it stands (§ *Build*); the
model-free gate passes on that image. **Inkling 2 Mini serves on it** (`./run-inkling2-mini`, 2026-12-02,
Plan 19 T3): the MX8 pack loaded in 37.5 s from a cold NFS read, every expert on the card, and the
first 106 requests all finished, prompts up to 177,771 tokens, long prompts read at about 13,000
tok/s and replies at 216 to 583 tok/s. **`./run-qwen3.8-flash-next` and `./run-hy4-flash` have not been booted on this image**, nor
on the two before it: `./run-qwen3.8-flash-next` last booted on v0.5.5 and `./run-hy4-flash` on v0.5.0. v0.6.1 and v0.6.2
remove or rename no flag. They add `POST /sleep` and `POST /wake`, which give the card to another
workload and take it back. Like the **request monitor** that v0.6.0 added (always on: the server
keeps each model's last 100 prompts and replies and serves them at `/api/monitor`), they answer
anyone the port answers unless `API_KEY` is set (§ *Run*).
The v0.6.0 image (`cu1343-sm120-111b050`, Plan 16) is kept as the rollback and takes every
launcher's flags as they are: `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-111b050 ./run-inkling2-mini`.
**Inkling 2 Mini** served on it from 2026-11-28 to 2026-12-02 (Plans 18 and 16): upstream's current
pack (`…NVFP4-MX8.basalt`, the default) loaded in 4.5 s, and 609 requests had finished when the log
was last read, prompts up to 307,614 tokens. The boot before that one failed: the pack in use
since v0.5.5 (`…NVFP4-q8.basalt`) loads on v0.6.0 and then ends every request with `inkling2
experts_gate_up: the experts' formats or shape`. v0.6.0's decode takes NVFP4 or MXFP8 experts only,
and that pack stores layers 20–23 as Q8_0; `./run-inkling2-mini` refuses that pack instead of starting
(§ *Prerequisites*). The MX8 pack has MXFP8 in those layers; its sha256 is the model card's.
v0.6.0 removed `--slot-full-context`: the launchers no longer pass it, and every slot gets the
whole `MAX_CONTEXT` without it.
The v0.5.7 image (`cu1343-sm120-400b411`, Plan 15) is kept too. It still needs the
removed flag for more than one slot:
`IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 EXTRA_ARGS=--slot-full-context ./run-qwen3.8-flash-next`
(`./run-hy4-flash` at one slot needs the `IMAGE_OVERRIDE` and `PLE_IO=direct`; for Inkling the
proven pair is that image with the old pack:
`IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 ./run-inkling2-mini /mnt/noir/scratch/ai/llm/models/vllm/jesdga/Inkling-2-Mini-NVFP4-q8.basalt`).
On that image
**Inkling 2 Mini** (`./run-inkling2-mini`, Plan 14) served from 2026-11-25 to 2026-11-28 (Plan 15 T2): every
expert on the card, 1 slot × 362144, 248 requests finished, prompts up to 197,253 tokens. On the
v0.5.5 image `./run-qwen3.8-flash-next` booted on 2026-11-21 from the NFS pack with buffered reads (Plan 13 T2: 68.4 GiB
loaded in 149.7 s, 3 slots × 362144, a 108,314-token prompt read in 9.4 s). The image holds nine
models and this project has launchers for three. The last boots
recorded in both modes are the v0.2.1-era image's (`cu1343-sm120-dc047a7`, Plan 01, 2026-11-04, local pack):
`./run-qwen3.8-flash-next` loaded in ~40 s, `./run-qwen3.8-flash-next --single` in ~34 s, a 63.29 GiB expert cache in VRAM; clients reach it
as `cosmo-6000` on `cosmo.lan:8700`. The defaults are the owner's choices, not measured winners —
tuning is a later plan. **Hy4-flash** (`./run-hy4-flash`, Plan 11) booted from the NFS pack on 2026-11-20:
86.2 GiB loaded in 105.8 s, every expert in VRAM (77.84 GiB), a 456-token prompt answered — and a
14,150-token prompt stalled on Engram reads from NFS until the engine's watchdog stopped it. From v0.6.0 `./run-hy4-flash` holds that table in RAM (`PLE_IO=ram`, Plan 17; not booted yet). Before that it needed
a local copy of the pack (below); no boot from one is recorded yet.

## Prerequisites

- Docker 29+ with BuildKit and the NVIDIA runtime, used as yourself (no `sudo`).
- The pack (173.1 GB). `./run-qwen3.8-flash-next` defaults to the NFS copy,
  `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Qwen3.8-FN-UD-Q6_K_XL.basalt` (owner's choice,
  2026-12-07, Plan 25 T1; it was the DQ6_K pack, 131.7 GB, from 2026-11-06; `models` here links to
  `/mnt/noir/scratch/ai/llm/models`). Its first boot from NFS hit the server's 900 s start timeout at 54% of
  the weights (2026-12-07): Plan 25 reads them in file order. Basalt loads weights with
  `O_DIRECT`, which over that copy ran at ~5–10 MB/s on 2026-11-04, before it was defragmented.
  `PACK=<path> ./run-qwen3.8-flash-next` or a first argument serves any other copy, for example a local one in the
  gitignored `models.local/`. Prefill reads the PLE n-gram table at random, 16 rows a
  token, so `PLE_IO=direct` from NFS (~2.9k IOPS, 4 KiB random reads, 2026-11-06) stalls a cold
  121k-token prompt past the engine's 60 s watchdog; the default `PLE_IO=ram` reads it once at boot.
- For `./run-inkling2-mini`, an Inkling 2 Mini pack whose routed experts are all NVFP4 or MXFP8. The default
  is upstream's current one,
  `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Inkling-2-Mini-NVFP4-MX8.basalt` (19,606,374,189
  bytes, sha256 `28ec7072…1b99`, the model card's; layers 0–19 NVFP4, 20–23 MXFP8), there since
  2026-11-28: `hf download jesdga/Inkling-2-Mini-Basalt Inkling-2-Mini-NVFP4-MX8.basalt --local-dir .`
  where the packs are kept. The v0.5.5 pack beside it (`Inkling-2-Mini-NVFP4-q8.basalt`, 19.7 GB,
  sha256 `f7b4e5f8…3787`, no longer published) keeps layers 20–23 as Q8_0. Basalt 0.6.0 loads that
  pack and then fails every request, so `./run-inkling2-mini` reads a pack's `experts.layout` and refuses it
  on the pinned image; with `IMAGE_OVERRIDE` set the image is your choice and it is served with a
  note. Basalt 0.6.1 on has a decode path for such layers again (upstream #917); it has not been
  booted here, so the refusal stays until one boot shows it. The model
  has no n-gram table, so nothing here needs `./preload`. `./run-inkling2-mini` also refuses a pack that is shorter
  than its own header says (a download still running under the final name); a downloader that
  writes a full-size temp file and renames it at the end is simply "pack not found" until then.
- Nothing else on `:8700`: stop `vllm` (`../vllmcustom`), `../ninfer` or `../ignis` first.

## Pins

`versions.env`: Basalt `d73479ec` (`main`, v0.12.0 and 2 commits, pinned 2026-12-28; before that `14a54d72`, v0.11.0, `313e2894`, `main`, v0.10.0 and 278 commits, `ae6bfba0`, `main`, v0.10.0 and 2 commits, `0a44663b`, `main`, v0.9.0 and 45 commits, `e013a79b`, v0.9.0, `bb70ebec`, v0.8.0, `fc721dec`, v0.7.3, `7f065b40`, v0.7.1, `bf55f01d`, v0.7.0, `fb5945a3`, `main`, unreleased, `9085245e`, v0.6.2,
`111b050d`, v0.6.0, `400b411c`, v0.5.7, `ff0b978d`, v0.5.5, `ad274aa8`, v0.5.0, `d3b75742`, v0.4.1, and `dc047a77`, the v0.2.1 engine), CUDA 13.4.3 devel and runtime images by digest, image repository
`iphands/basalt-blackwell`. Moving the pin is a plan: `context/plans/RULES.md`.

## Build

```bash
PREFLIGHT_ONLY=1 ./build   # checks only: vendor/basalt at the pin, base digests, Dockerfile lint
./build                    # the image iphands/basalt-blackwell:cu1343-sm120-d73479e (log in captures/)
```

`./build` manages `vendor/basalt` (cloned on first use, checked out at `BASALT_SHA`) and refuses
a dirty checkout. It also applies our local patches, `patches/*.patch`, inside the image build
(never in `vendor/basalt`): each must fit the pin exactly or the build stops, and the image's
`ai.basalt.patches` label names each with its hash. The first (Plan 12):
`0001-buffered-io-switch.patch` — with `BASALT_BUFFERED_IO=1` in its environment the engine reads
files through the OS cache instead of with `O_DIRECT`; without it, upstream's behaviour. The image
built for the pin carries it: the label `ai.basalt.patches` reads
`0001-buffered-io-switch.patch:464ef2bdd98a`.
A repin must show the patch still fits: `PREFLIGHT_ONLY=1 ./build` prints `== patch fits: …` or
stops. It stopped at v0.6.0, where upstream rewrote `DirectFile`'s open; the patch was re-fitted
(Plan 16) and its hash changed with it; at v0.6.2, `fb5945a`, v0.7.0, v0.7.1, v0.7.3 and v0.8.0 it fits unchanged (Plans 19, 21, 24, 26, 28 and 29);
at v0.9.0 one include line was re-fitted, since upstream's `file.cpp` includes `<cstdlib>` itself (Plan 31).
A second one (Plan 23), `0002-held-fence-calls.patch`, was carried by the `fb5945a` image of
2026-12-04 and retired at v0.7.0 (Plan 24), where upstream fixed the same leak (`d7a3f4e2d`): a code fence
the model's thinking leaves open no longer sends the answer's tool calls to the client as text. Gate step 2c
checks that the pinned parser still takes such a call. A third (Plan 25), `0003-load-in-file-order.patch`:
with `BASALT_LOAD_ORDER=file` the start's pass reads every file read (the cards' share and RAM's) in one queue
sorted by file and offset, so a pack is read once, front to back, instead of the expert-cache prefill's ~19k
blobs in profile order; `BASALT_LOAD_THREADS=N` (1–64) sets the readers (upstream: 8). Unset, upstream's
order. Images from 2026-12-07 on carry it. It stopped fitting at v0.7.3: Basalt 0.7.2 gave the loader named
parts of the start's total and a label for the host reads, both written for upstream's order. It was re-fitted
(Plan 28), again at v0.8.0 for its test alone, which upstream split in two files (Plan 29), and at v0.9.0 for the test's
call alone, beside upstream's new `preallocated_staging` case (Plan 31). Its hash changed each time: the v0.9.0 image's label reads
`0001-buffered-io-switch.patch:f818de048e41 0003-load-in-file-order.patch:7a1b05eb69c3`. The image builds no tests (`-DBUILD_TESTING=OFF`):
`scripts/loader-test` builds Basalt's `loader_test` on this host from the pin with every patch applied, as the
Dockerfile applies them, and runs it on the RTX PRO 6000 (`GPU=none`: the host cases only; `--help`). The configure line passes `-DBASALT_MODELS=all`, required
from v0.6.0 to v0.7.3: every model upstream ships, nine at v0.6.2 (seven at v0.6.0), less the deprecated ones from v0.12.0. The image keeps Basalt's source-tree layout at `/opt/basalt` (`bin/`, `serve/`,
`tools/`, `data/`, and a `.venv` with the versions upstream's `uv.lock` pins, made by the build with uv since v0.8.0) because the binary takes
the directory above its own `bin/` as its install root and runs the Python server from there.

## Publish

```bash
DRY_RUN=1 ./publish        # print the tags, touch nothing (also accepts PUSH_DRY_RUN=1)
./publish                  # owner-only: publish what versions.env pins
TAG=cu1343-sm120 ./publish # take the image from another local tag instead of the pin's own name
```

Three tags go up: the immutable `cu1343-sm120-d73479e` that `./build` made, the moving
`cu1343-sm120`, and `latest`. `./build` mints no `:latest`, so `./publish` owns it, and it only ever
takes it for the newest local build of the pinned commit. Every name is read from the image's own
`ai.basalt.*` labels, never from the tag it was handed. Needs a terminal on stdin and a
`docker login`.

## Run

```bash
./run-qwen3.8-flash-next                      # 3 slots, each with the full 362144-token context
./run-qwen3.8-flash-next --single             # 1 slot, 362144 tokens
DRY_RUN=1 ./run-qwen3.8-flash-next            # every check, print the docker command, start nothing
./run-qwen3.8-flash-next --help               # the knob table
```

Clients use `http://cosmo.lan:8700/v1` (OpenAI) or `http://cosmo.lan:8700` (Anthropic) and must
name the model `cosmo-6000`; any other name gets a 404. Stop the server with Ctrl+C or
`docker stop basalt`.

| Knob (env) | Default | Basalt setting |
|---|---|---|
| `PACK` / first argument | `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Qwen3.8-FN-UD-Q6_K_XL.basalt` | `serve <pack>`; its directory is mounted read-only at `/models` |
| `PARALLEL` | `3`; `1` with `--single` | `--max-running` (1..8), or `--parallel` on an image of v0.6.2 or older: the launchers read which from the image's label. After v0.6.2 the slots share one KV pool and each can reach `MAX_CONTEXT`; up to it each holds its own cache |
| ~~`SLOT_FULL_CONTEXT`~~ | gone | Basalt 0.6.0 removed `--slot-full-context` and the per-slot split: every slot holds the whole `MAX_CONTEXT`, at N× the KV cache, with no flag. `SLOT_FULL_CONTEXT=0` is refused; `1` is accepted and does nothing |
| `MAX_CONTEXT` | `362144` | `--max-context` |
| `KV` | `int8` | `--kv` (`fp16`, `int8`, `nvfp4`, `k8v4`); v0.8.0 dropped `q4_0`, another name for `nvfp4` |
| `PLE_IO` | `ram` | `--ple-io`: `ram` locks the 28.8 GB PLE n-gram table in RAM at boot (~27 GiB, held for the server's life); `direct` reads 16 random 4 KiB rows per prompt token from the pack |
| `VISION` | `dynamic` | `--vision` (`off`, `dynamic`, `cpu`, a GPU number) |
| `BUFFERED_IO` | `1` | `-e BASALT_BUFFERED_IO=1`: the engine reads files through the page cache (our patch, § *Build*); `0` is upstream's `O_DIRECT`, which no cache on this machine can serve. An image built before the patch ignores it, and the launcher says so |
| `LOAD_ORDER` | `file` | `-e BASALT_LOAD_ORDER=file`: the engine's start reads the pack once, front to back (our patch `0003`, § *Build*; Plan 25); `plan` is upstream's order — the expert cache's ~19k blobs in profile order, random reads that ran at ~70 MB/s from NFS (2026-12-07). An image built before the patch ignores it, and the launcher says so |
| `LOAD_THREADS` | empty (the engine's 8) | `-e BASALT_LOAD_THREADS=N`, 1..64: the start's readers (patch `0003`) |
| `PORT` | `8700` | `--port`, published on `0.0.0.0` |
| `ALIAS` | `cosmo-6000` | `--alias`: the one model name requests must use |
| `ALLOWED_HOSTS` | `cosmo.lan` and `$(hostname)` | `--allowed-host` per name: Basalt refuses unknown `Host` names (IPs and `localhost` always pass) |
| `API_KEY` | none | `--api-key`; without one Basalt warns that it is open to the network. **From v0.6.0 that includes reading:** the server's request monitor keeps each model's last 100 requests (prompt, reply, reasoning) in memory and serves them at `/api/monitor` (page `/api-monitor`) with this key as its only guard. **From v0.6.1 it includes control too:** `POST /sleep` unloads the model from the card (requests then get `503`) until a `POST /wake` |
| `NAME` | `basalt` | the container name |
| `CACHE_DIR` | `storage/cache` | mounted at `~/.cache` (Basalt's engine log and disk-cached conversations) |
| `EXTRA_ARGS` | none | appended last to the serve flags (last wins) |
| `IMAGE_OVERRIDE` | the newest image built for `BASALT_SHA` | the image to run |

`./run-qwen3.8-flash-next` refuses to start while anything publishes `:8700` or a `vllm`, `ninfer`, `ignis` or
`basalt` container runs, and refuses a pack that is not a `.basalt` file (a `.ninfer` path is named
as NInfer's) or that is an Inkling 2 Mini, a DeepSeek-V4.1-Flash, a Mistral 5 Nano or a Muse Glimmer 1.5 pack (it names `./run-inkling2-mini`, `./run-deepseek-v4.1-flash`, `./run-mistral5-nano` or `./run-muse-glimmer1.5-30b`) or a Hy4-flash or Hy4.1-flash pack (it names `./run-hy4.1-flash`). Requests from the host arrive through the docker bridge, so Basalt treats them as
remote for images: `data:` URLs work; image URLs and paths need `--image-url-host` /
`--image-dir` in `EXTRA_ARGS`.

### Qwen4-35B-A3B, for coding: `./run-qwen4-35b-a3b`

```bash
./run-qwen4-35b-a3b                # 6 slots, each up to 400000 tokens, reasoning effort xhigh
PARALLEL=3 ./run-qwen4-35b-a3b     # fewer slots (1..8); ./run-qwen4-35b-a3b --single is one
EFFORT=high ./run-qwen4-35b-a3b    # the model card's own default effort
DRAFTER=dflash2 ./run-qwen4-35b-a3b  # the engine's own drafter on one card, as before 2026-12-07
```

`./run-qwen3.8-flash-next` with other defaults, so every `./run-qwen3.8-flash-next` knob works: the Qwen4 pack, `MAX_CONTEXT=400000`,
`PARALLEL=6` (six slots on one KV pool; `./run-qwen3.8-flash-next` itself starts three), `--reasoning-effort xhigh`
(`EFFORT`; the card's default is `high`), thinking capped at 262,144 tokens, and temperature 1.0, top-p 0.95,
top-k 20, no penalties, and `--drafter mtp` (`DRAFTER`): the pack's MTP layer, with Qwen's updated weights of
2026-12-07, drafts in place of the DFlash 2 block drafter the engine picks on one card (Plan 27, the owner's choice;
by the model card's numbers about as fast on structured output and faster on conversation and prose; not yet
measured here). The model cards give no coding-only settings; these are Qwen's for thinking mode.
What a request sends wins over them.

### Warm a pack's Engram table: `./preload`

```bash
./preload PACK.basalt             # read the pack's engram section from NFS so it is cached, then check
./preload --check PACK.basalt     # only sample it: still cached? (exit 1 when cold)
./preload --list PACK.basalt      # the pack's sections: name, offset, bytes
DRY_RUN=1 ./preload PACK.basalt   # print the dd command, read nothing
```

`./preload` is for a pack served from NFS with `PLE_IO=direct` (`./run-deepseek-v4.1-flash`'s default); with `PLE_IO=ram` the
engine reads the table itself at start. It has no default pack since Plan 38. It takes the section's offset and size from the
pack's own table and reads it the way the engine will: through the page cache with `BUFFERED_IO=1` (the default; this machine
and noir both keep it), with `O_DIRECT` under `BUFFERED_IO=0` (only noir keeps it); give it the launcher's value. The effect
lasts until the pages are evicted or noir reboots; `--check` times 200 random 4 KiB reads (about 0.5 ms each when cached,
14 ms when noir has to seek). A local pack needs none of this.

### Inkling 2 Mini: `./run-inkling2-mini`

```bash
./run-inkling2-mini                  # 4 slots, each up to 362144 tokens (one KV pool)
DRY_RUN=1 ./run-inkling2-mini        # every check, print the docker command, start nothing
./run-inkling2-mini --help           # the knob table
```

Same container, port, alias, cache directory and refusals as `./run-qwen3.8-flash-next`; the engine flags are Inkling 2
Mini's own. `PORT`, `ALIAS`, `ALLOWED_HOSTS`, `API_KEY`, `NAME`, `CACHE_DIR`, `EXTRA_ARGS`,
`IMAGE_OVERRIDE`, `BUFFERED_IO`, `LOAD_ORDER` and `LOAD_THREADS` work as above. The rest:

| Knob (env) | Default | Basalt setting |
|---|---|---|
| `PACK` / first argument | `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Inkling-2-Mini-NVFP4-MX8.basalt` | `serve <pack>`; must be a whole Inkling 2 Mini pack (`general.architecture` `inkling2`) whose routed experts the image can decode (NVFP4 or MXFP8 on the pinned one) — a Flash-Next pack is refused with a pointer to `./run-qwen3.8-flash-next`, a Hy4-flash pack to `./run-hy4-flash`, a DeepSeek-V4.1-Flash pack to `./run-deepseek-v4.1-flash`, a Mistral 5 Nano pack to `./run-mistral5-nano`, a Muse Glimmer 1.5 pack to `./run-muse-glimmer1.5-30b`, an incomplete file with both byte counts |
| `MAX_CONTEXT` | `362144` | `--max-context`, 1024 to 1048576 (the model's maximum; the engine's own default is 8192) |
| `KV` | `fp16` | `--kv` (`fp16`, `fp8`): 32 KiB a position, 16 KiB with `fp8` |
| `PARALLEL` | `4` | `--max-running`, or `--parallel`, as for `./run-qwen3.8-flash-next` (1..8; the engine takes up to 64 from v0.6.0). The owner's choice (Plan 20, 2026-12-02); before it, `1`. The slots share one KV pool and each can reach `MAX_CONTEXT`; by the engine's own sizing all four can hold 362,144 tokens at once with every expert on the card — not booted yet. `PARALLEL=1` serves one request at a time; `EXTRA_ARGS='--kv-pool full'` holds every slot's whole context from the start (v0.8.0 removed `--no-kv-pool`) |
| `VISION` | `dynamic` | `--vision` (`off`, `dynamic` — the only image mode; no video) |

The model runs on one card: about 16.3 GiB of weights, so on this one every expert should stay in
VRAM at any context (arithmetic from upstream's figures, not measured here). Drafting is on by
default; `EXTRA_ARGS='--spec 1'` turns it off. Thinking is set per request (`reasoning_effort`:
`none`, `minimal`, `low`, `medium`, `high`, `xhigh`, `max`, or 1 to 100), and there is no hard
switch: at `none` the model still writes a short thinking block, so leave room in `max_tokens`.
These defaults are starting values (`./run-qwen3.8-flash-next`'s context, upstream's KV default), not measured and not
yet the owner's choices.

### DeepSeek-V4.1-Flash: `./run-deepseek-v4.1-flash`

```bash
./run-deepseek-v4.1-flash                  # 4 slots, each up to 400000 tokens (one KV pool), the 1214 UD-IQ1_M pack
DRY_RUN=1 ./run-deepseek-v4.1-flash        # every check, print the docker command, start nothing
./run-deepseek-v4.1-flash --help           # the knob table
```

Same container, port, alias, cache directory and refusals as `./run-inkling2-mini`; the engine flags are
DeepSeek-V4.1-Flash's own (architecture `deepseek41`, Basalt's guide: `vendor/basalt/docs/models/deepseek41.md`).
`PORT`, `ALIAS`, `ALLOWED_HOSTS`, `API_KEY`, `NAME`, `CACHE_DIR`, `EXTRA_ARGS`, `IMAGE_OVERRIDE`, `BUFFERED_IO`,
`LOAD_ORDER` and `LOAD_THREADS` work as above. The rest:

| Knob (env) | Default | Basalt setting |
|---|---|---|
| `PACK` / first argument | `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/DeepSeek-V4.1-Flash-1214-UD-IQ1_M.basalt` | `serve <pack>`; must be a whole DeepSeek-V4.1-Flash pack (`general.architecture` `deepseek41`) — another model's pack is refused with a pointer to its launcher, an incomplete file with both byte counts, a `.gguf` with a pointer to upstream's converter |
| `MAX_CONTEXT` | `400000` | `--max-context`, 1024 to 1048576 (the pack's maximum; the engine's own default is 8192). 400000 is Opencode's limit for `cosmo-6000`; with `fp8` a position is 920 bytes, so even 1048576 is under 1 GiB |
| `KV` | `fp8` | `--kv` (`fp8`, `fp16`): `fp8` is the engine's default and rounds as DeepSeek's reference does; `fp16`, 3,200 bytes a position |
| `PARALLEL` | `4` | `--max-running` (1..64). The slots share one KV pool and each can reach `MAX_CONTEXT`; the expert tier is sized beside one whole context either way |
| `PLE_IO` | `direct` | `--ple-io`: `direct` (the engine's default) reads Engram rows from the pack; `ram` holds the whole 103 GiB table in RAM, leaving about 20 GiB of this host's 125 for experts |
| `VISION` | `dynamic` | `--vision` (`off`, `dynamic`): the projector borrows card memory only while a request's pictures are read |

The 1214 UD-IQ1_M pack is 260 GB: 123 GiB of routed experts, a 103 GiB Engram table, the DSpark drafter
(7.4 GiB) and a vision projector. On this host the experts fill the card and the rest go to RAM; the
Engram table does not fit in RAM beside them, so it is read by row from the pack — from NFS here, through
this machine's page cache with `BUFFERED_IO=1`. If prompts crawl, `./preload <pack>` reads the table once
to warm the caches (the launcher prints the command). Drafting is on by default: `EXTRA_ARGS='--spec 0'`
turns it off, `'--spec 3'` is upstream's best on code. One card only: the RTX 4060 could be a peer
(`--gpu 0,1 --gpu-mode peer`) only in an image built with `-DPEER_ADA=ON`, which ours is not. These
defaults are starting values (Plan 30), not measured and not yet the owner's choices; no boot is recorded yet.

### Mistral 5 Nano Preview: `./run-mistral5-nano`

```bash
./run-mistral5-nano                  # 6 slots, each up to 1048576 tokens (one KV pool), effort max, the MXFP4 pack
./run-mistral5-nano --single         # one slot
DRY_RUN=1 ./run-mistral5-nano        # every check, print the docker command, start nothing
./run-mistral5-nano --help           # the knob table
```

Same container, port, alias, cache directory and refusals as `./run-deepseek-v4.1-flash`; the engine flags are
Mistral 5 Nano's own (architecture `mistral5`, Basalt's guide: `vendor/basalt/docs/models/mistral5.md`). Needs an image
of Basalt v0.9.0 or later. `PORT`, `ALIAS`, `ALLOWED_HOSTS`, `API_KEY`, `NAME`, `CACHE_DIR`, `EXTRA_ARGS`, `IMAGE_OVERRIDE`,
`BUFFERED_IO`, `LOAD_ORDER` and `LOAD_THREADS` work as above. The rest:

| Knob (env) | Default | Basalt setting |
|---|---|---|
| `PACK` / first argument | `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Mistral-5-Nano-Preview-MXFP4.basalt` | `serve <pack>`; must be a whole Mistral 5 Nano pack (`general.architecture` `mistral5`) — another model's pack is refused with a pointer to its launcher, an incomplete file with both byte counts |
| `MAX_CONTEXT` | `1048576` | `--max-context`, 1024 to 1048576 (the model's training length; the engine's own default is 32768). A position is about 6.4 KB (the DeltaProduct layers keep no growing cache), so the whole context is 6.4 GiB |
| `KV` | `fp8` | `--kv` (`fp8`, `int8`), the same bytes: `fp8` is the release's own rows and what upstream's quality figures used |
| `PARALLEL` | `6`; `1` with `--single` | `--max-running` (1..64). The slots share one KV pool and each can reach `MAX_CONTEXT` |
| `EFFORT` | `max` | `--reasoning-effort` (`low`, `high`, `max`) for requests that name none; `high` is the release's default, `max` its most thorough, and the level its coding-agent results were measured at |
| `VISION` | `dynamic` | `--vision` (`off`, `dynamic`): the encoder runs on the card and borrows up to 0.85 GiB of expert copies while a picture is read |

Sampling is Mistral's (`temperature 1.0`, `top_p 1.0`, `min_p 0.005`, also the pack's own defaults) with `top_k 0` and
no penalties, passed so that Basalt's own `top_k 20` and `top_p 0.95` do not apply; a request's values win. The pack
is 59.2 GB: 46.2 GiB of MXFP4 experts (512 a layer, top 10) and 8.9 GiB of projections, head, embedding and vision
tower. Upstream sizes it for a 32 GB card that holds about 270 of 512 experts a layer; by the sizes, this card has room
for all of them (the start's `weights:` line says how many it holds; not yet seen on a boot). The MTP drafter is on (`--spec 4`, the engine's default): `EXTRA_ARGS='--spec 0'` turns it off. One card only: a
layer split is refused for this model, and the RTX 4060 could be a peer only in an image built with `-DPEER_ADA=ON`.
These defaults are starting values (Plan 32), not measured here; no boot is recorded yet.

### Muse Glimmer 1.5: `./run-muse-glimmer1.5-30b`

```bash
./run-muse-glimmer1.5-30b                # 6 slots, each up to 1048576 tokens (one KV pool), int8 KV, effort xhigh, the NVFP4 pack
./run-muse-glimmer1.5-30b --single       # one slot
DRY_RUN=1 ./run-muse-glimmer1.5-30b      # every check, print the docker command, start nothing
./run-muse-glimmer1.5-30b --help         # the knob table
```

Same container, port, alias, cache directory and refusals as `./run-mistral5-nano`; the engine flags are Muse Glimmer 1.5's own
(architecture `museglimmer`, Basalt's guide: `vendor/basalt/docs/models/museglimmer.md`). Needs an image of Basalt v0.10.0
or later. `PORT`, `ALIAS`, `ALLOWED_HOSTS`, `API_KEY`, `NAME`, `CACHE_DIR`, `EXTRA_ARGS`, `IMAGE_OVERRIDE`, `BUFFERED_IO`,
`LOAD_ORDER` and `LOAD_THREADS` work as above. The rest:

| Knob (env) | Default | Basalt setting |
|---|---|---|
| `PACK` / first argument | `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Muse-Glimmer-1.5-30B-NVFP4.basalt` | `serve <pack>`; must be a whole Muse Glimmer 1.5 pack (`general.architecture` `museglimmer`) — another model's pack is refused with a pointer to its launcher, an incomplete file with both byte counts |
| `MAX_CONTEXT` | `1048576` | `--max-context`, 1024 to 1048576 (the pack's `context_length`). Only the 13 global layers grow with it, 6.9 KiB a position at int8, so the whole context is 6.9 GiB |
| `KV` | `int8` | `--kv` (`fp16`, `fp8`, `int8`, `nvfp4`): `int8` is what upstream's quality and speed figures used; `nvfp4` is Meta's recipe for the global layers (a little lower quality, half of int8's memory); `fp16` the engine's default |
| `PARALLEL` | `6`; `1` with `--single` | `--max-running` (1..64). The slots share one KV pool and each can reach `MAX_CONTEXT` |
| `EFFORT` | `xhigh` | `--reasoning-effort` (`low`, `medium`, `high`, `xhigh`) for requests that name none: the template's strengths 8, 32, 256, 512; `max` means `xhigh` |
| `VISION` | `dynamic` | `--vision` (`off`, `dynamic`): pictures and video, read by the vision tower, whose weights wait in page-locked RAM |

Sampling is the pack's own (`temperature 1.0`, `top_p 0.95`, `top_k 64`) with `min_p 0` and no penalties, passed so the
start line shows them; a request's values win. The pack is 19.3 GB: 16.3 GiB on the card (the dense model, embedding,
head and Meta's DFlash 2 drafter) and a 1.6 GiB vision tower in page-locked RAM. The drafter is on (`--spec 16`, the
engine's default with this pack): `EXTRA_ARGS='--spec 0'` turns it off. On this card the first boot (2026-12-19) left
77,942 MiB of VRAM free with a 74.94 GiB KV pool, read a 26,845-token prompt at 11,619 tok/s and parsed every tool call of an
agent's first 26 requests. These defaults are starting values (Plan 33), not tuned.

### Hy4.1-flash: `./run-hy4.1-flash`

```bash
./run-hy4.1-flash                  # 4 slots, each up to 400000 tokens (one KV pool), fp8 KV, the Engram table in RAM, the NVFP4 pack
./run-hy4.1-flash --single         # one slot
DRY_RUN=1 ./run-hy4.1-flash        # every check, print the docker command, start nothing
./run-hy4.1-flash --help           # the knob table
```

Same container, port, alias, cache directory and refusals as `./run-mistral5-nano`; the engine flags are Hy4.1-flash's own
(architecture `hy4flash`, shared with Hy4-flash, whose packs it also takes; Basalt's guide:
`vendor/basalt/docs/models/hy41-flash.md`). Needs an image of Basalt v0.12.0 or later. `PORT`, `ALIAS`, `ALLOWED_HOSTS`, `API_KEY`,
`NAME`, `CACHE_DIR`, `EXTRA_ARGS`, `IMAGE_OVERRIDE`, `BUFFERED_IO`, `LOAD_ORDER` and `LOAD_THREADS` work as above. The rest:

| Knob (env) | Default | Basalt setting |
|---|---|---|
| `PACK` / first argument | `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/Hy4.1-flash-NVFP4.basalt` | `serve <pack>`; must be a whole `hy4flash` pack — another model's pack is refused with a pointer to its launcher, an incomplete file with both byte counts |
| `MAX_CONTEXT` | `400000` | `--max-context`, 1024 to 1048576 (the engine's own default is 8192); 400000 is Opencode's limit for `cosmo-6000` |
| `KV` | `fp8` | `--kv` (`fp16`, `fp8`, `int8`, `nvfp4`): 14.6, 8.6, 9.2 and 5.8 KB a position, so 5.4, 3.2, 3.4 or 2.2 GiB at 400000. `fp16` is the engine's default and the closest to BF16, but beside `VRAM_RESERVE_MIB` it leaves room for about 275,000 tokens (an estimate). `int8` lost fewer top picks than `fp8` in upstream's check on short chunks (0.33 points against 0.72), but upstream calls it and `nvfp4` experimental here, and only `fp16` and `fp8` have a long-context check (needles found in 253,410 tokens, on Hy4-flash) |
| `VRAM_RESERVE_MIB` | `2560` | `--vram-reserve-mib`: what the KV cache leaves free on the card, where a picture is read (1,213 MiB up to 1,024 tokens, about 2 GiB for the largest, 4,096; an estimate). With every expert at home on the card the engine has no copies to lend a picture, and its own default, 512, let long conversations take the room: `no device memory for the image encoder` (2026-12-28) |
| `PLE_IO` | `ram` | `--ple-io` (`ram`, `direct`): the Engram table, 64 rows a prompt token. `ram` holds its 59 GiB in RAM while the server runs; `direct` reads rows from the pack, which stalled a 14,150-token prompt from NFS with Hy4-flash (2026-11-20) |
| `PARALLEL` | `4`; `1` with `--single` | `--max-running` (1..64). The slots share one KV pool. It always has room for one whole `MAX_CONTEXT`; past what is free it grows by taking expert copies off the card |
| `EFFORT` | `high` | `--reasoning-effort` (`high`, `none`) for requests that name none; the model has no other level, and `low` to `max` from a request mean `high` |
| `VISION` | `dynamic` | `--vision` (`off`, `dynamic`): pictures, no video |

Sampling is Tencent's (`temperature 0.9`, `top_p 1.0`) with `top_k 0`, `min_p 0` and no penalties; a request's values win. The pack is
158,758,767,345 bytes, sha256 `42674d2f…44eb` (the model card's): 77.8 GiB of NVFP4 experts (512 a layer, top 16), the 59 GiB Engram table, 7.5
GiB of dense weights, the DFly2.1 drafter and the vision encoder. Hy4-flash's pack of the same size held every expert on this card and left
6.4 GiB free (2026-11-20), with nothing else on it. **Stop the image server for full speed**: with its 15 GiB on the card, about a fifth of the
experts go to RAM (an estimate), where the CPU computes them, beside the Engram table's 59 GiB. To run both, raise
`VRAM_RESERVE_MIB`: the image server decodes in what stays free, and this model's pictures are read there too. The drafter is on: `EXTRA_ARGS='--spec 0'` turns it off.
These defaults are starting values (Plan 40); no boot with this `KV` and `VRAM_RESERVE_MIB` is recorded yet.

### Two servers on one card: `./run-two`

```bash
./run-two                 # Muse Glimmer 1.5 on :8700, then Qwen4-35B-A3B on :8710, 400000 tokens each; Ctrl-C stops both
DRY_RUN=1 ./run-two       # both launchers' checks and docker commands, start nothing
./run-two --help          # the knob table
```

It runs `./run-muse-glimmer1.5-30b`, waits until that server's `/health` says `"loaded": true`, then runs
`./run-qwen4-35b-a3b`, through the launchers' own knobs (`PORT`, `NAME`, `ALIAS`, `MAX_CONTEXT`, `EXTRA_ARGS`). Their output
is prefixed `[muse]` and `[qwen4]`; when either server exits, or on Ctrl-C, both containers are stopped.

Both get `--kv-pool full`: each holds every slot's whole context from start, so neither grows its KV into the other's VRAM
(by default both pools grow into free VRAM, and two on one card race for it). By the recorded starts that is about 34 GiB
for Muse and 47 GiB for Qwen4, of 96. Muse starts first because it refuses a KV floor that does not fit; Qwen4 places its
expert cache in what is left.

| Knob (env) | Default | What it sets |
|---|---|---|
| `MAX_CONTEXT` | `400000` | both servers' `MAX_CONTEXT` |
| `KV_POOL` | `full` | both servers' `--kv-pool` (`full`, `on`, or a token count as a floor) |
| `MUSE_PORT` / `QWEN4_PORT` | `8700` / `8710` | each server's `PORT` |
| `MUSE_NAME` / `QWEN4_NAME` | `basalt` / `basalt-qwen4` | the containers; Muse keeps the usual name, so a single launcher still refuses while it runs |
| `MUSE_ALIAS` / `QWEN4_ALIAS` | `cosmo-6000` / `cosmo-6000-qwen4` | each server's `--alias` |
| `MUSE_EXTRA_ARGS` / `QWEN4_EXTRA_ARGS` | empty | each server's extra flags, after `--kv-pool` |
| `READY_TIMEOUT` | `900` | seconds to wait for each server to load |

`BUFFERED_IO`, `LOAD_ORDER`, `LOAD_THREADS`, `ALLOWED_HOSTS`, `API_KEY`, `CACHE_DIR` and `IMAGE_OVERRIDE` reach both. A single
launcher's own knobs (`PACK`, `PORT`, `NAME`, `ALIAS`, `KV`, `EFFORT`, `PARALLEL`, `VISION`, `DRAFTER`, `EXTRA_ARGS`) are cleared
so one server's value cannot reach the other. Each server decodes slower while the other works: the card is shared.
