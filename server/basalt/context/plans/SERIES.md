<!-- hands-plan:v1 2026-11-04 -->
# basalt — Plan Series

Dependency chain and status of every plan. **Read this before creating a plan. Update it whenever
a plan is added, starts, completes, or is abandoned** — in the same commit as that change.

Plan status: `pending` | `in-progress` | `blocked` | `done` | `abandoned`.
Plans further out are intentionally light: an untouched pending plan is a **hypothesis, not a
contract** — re-read and revise it before starting (RULES.md Rule C).

**Next free plan number: `41`.** <!-- hp:next-free -->

> **North star (user directive, 2026-11-04):** serve Qwen3.8-Flash-Next through
> [Basalt](https://github.com/jesdga95/basalt), source-built from a pinned commit in our own
> container tuned for the RTX PRO 6000 (sm_120), launched by `./run` on `:8700` with a `.basalt`
> pack (`Qwen3.8-FN-NVFP4-DQ6_K` is upstream's default). Hints come from `../vllmcustom`
> (container shape, `:8700`, run-as-yourself). <!-- hp:north-star -->
>
> **Out of scope (owner decision, 2026-11-04):** the
> `jesdga/Qwen3.8-27B-QUASAR-DFlash2-nvfp4-NInfer` artifact first named for `./run`. It is a
> `.ninfer` file of the dense 27B; Basalt loads only Flash-Next `.basalt` packs
> (`context/distilled.md`). It belongs in `../ninfer`.
>
> **Widened (owner request, 2026-11-20):** also serve Tencent's **Hy4-flash**, which Basalt builds from
> v0.5.0 on, through a second launcher, `./run-hy4` (Plan 11). The out-of-scope note above predates
> that release: Basalt now loads four model families, and this project serves two of them. `.ninfer`
> files are still NInfer's. *(2026-12-23: the Hy4-flash launcher was removed with its pack, Plan 38.)*
>
> **Ordering principle:** boot before tune — a pinned image and a `./run` that boots a pack land
> before any setting is called optimized.

## Currently Active <!-- hp:active -->

<!-- One line per in-progress plan, in the order they should be worked:
     - **Plan NN** — <title>: in progress, X/Y tasks done; next TN (<short title>).
     When nothing is in progress: "None in progress — next up: Plan NN (`/hands-plan resume NN`)." -->

*2026-12-23 (Plan 38):* `./run-hy4-flash` (`./run-hy4` in older entries) and its pack are gone; the boots of it that entries below still
list are no longer owed. The packs of `./run-qwen3.8-flash-next`, `./run-inkling2-mini` and `./run-deepseek-v4.1-flash` are gone too, but those
launchers stay: their owed boots wait until a pack is back.

- **Plan 08** — Repin Basalt to v0.4.1 and rebuild: in progress, 3/5 tasks done (T1: `./run` honours a
  pack argument again; T2: pin at `d3b7574`, image `cu1343-sm120-d3b7574` built, gate 1–6 pass on it; T4:
  Plans 02 and 03 abandoned, Plan 09 registered); next **T3**, **blocked on the owner**: `./run` and
  `./run --single`, a real reply each. The new image has not been booted. Then T5, harvest and close.
- **Plan 10** — Repin Basalt to v0.5.0 and rebuild: in progress, 1/3 tasks done (T1: pin at `ad274aa`,
  image `cu1343-sm120-ad274aa` built, gate 1–6 pass on it); next **T2**, half recorded (the default
  boot came up on engine 0.5.0 with 3 × 362144) and **blocked on the owner**: a real reply from that
  boot, then `./run --single` with a reply. Then T3, harvest and close. Plan 08 stays
  open beneath it (owner decision 2026-11-20: settle it later).
- **Plan 12** — Buffered-io patch: in progress, 2/5 tasks done (T1: `patches/0001`, the Dockerfile
  step, `./build`'s fit check; T2: `BUFFERED_IO=1` by default in `./run`, `./run-hy4`, `./preload`);
  next **T3**, **blocked on the owner's `./build`** (the image on disk has no patch, so the switch
  does nothing yet), then T5; T4, a Hy4-flash boot, is skipped (Plan 38).
- **Plan 13** — Repin Basalt to v0.5.5 and rebuild: in progress, 1/3 tasks done (T1: pin at `ff0b978`,
  image `cu1343-sm120-ff0b978` built with the buffered-io patch, gate 1–6 with 5b pass on it); **T2 is
  half recorded and blocked on the owner**: `./run` serves on the new image (engine 0.5.5, buffered reads,
  3 × 362144); still needed, `./run-hy4` on it with a reply. Then T3, harvest and close.
- **Plan 14** — Inkling 2 Mini launcher `./run-ink`: in progress, 4/5 tasks done (T1: the launcher, the
  completeness check, gate steps 1 and 4; T2: `./run` and `./run-hy4` name `./run-ink`; T3: the pack is
  downloaded, its hash is the model card's, gate steps 4, 5 and 5b run on it; T4: the owner's boot of
  2026-11-22, 870 requests served on the v0.5.5 image, every expert on the card); next **T5**, harvest
  and close.
- **Plan 15** — Repin Basalt to v0.5.7 and rebuild: in progress, 1/3 tasks done (T1: pin at `400b411`,
  image `cu1343-sm120-400b411` built with the buffered-io patch, gate 1–6 with 5b pass on it); **T2 is
  one-third recorded and blocked on the owner**: `./run-ink` has served on the new image since 2026-11-25
  (248 requests, the 0.5.5 pack loads); `./run` and `./run-hy4` have not been booted on it. Then T3.
- **Plan 16** — Repin Basalt to v0.6.0: in progress, 2/4 tasks done (T1: `-DBASALT_MODELS=all`; T2: pin at
  `111b050`, the patch re-fitted (`9749aedd8f99`), launchers without `--slot-full-context`, image
  `cu1343-sm120-111b050` built, gate 1–6 with 5b pass on it); **T3 is one-third recorded and blocked on
  the owner**: `./run-ink` with the 0.5.5 pack failed every request (v0.6.0 decodes NVFP4/MXFP8 experts
  only), and with the MX8 pack it serves (Plan 18 T2; 609 requests, all `end=stop`, from 2026-11-28 to
  2026-12-02). `./run` and `./run-hy4` have not been booted on it. Then T4, harvest and close.
- **Plan 19** — Repin Basalt to v0.6.2: in progress, 2/4 tasks done (T1: `./run-ink`'s pack-format
  check names Basalt 0.6.0 as the engine that cannot decode a Q8_0 layer, and still refuses with no
  `IMAGE_OVERRIDE`; T2: pin at `9085245`, image `cu1343-sm120-9085245` built by the owner on
  2026-12-02 with the patch unchanged and nine models, gate 1–6 pass on it). **T3** is one-third
  recorded and **blocked on the owner**: `./run-ink` serves from the new image (106 requests, all
  `end=stop`, prompts up to 177,771 tokens); `./run` and `./run-hy4` have not booted on it. Then
  T4, harvest and close.
- **Plan 20** — Inkling 2 Mini four slots by default (`PARALLEL=4` in `./run-ink`): in progress, 1/3
  tasks done (T1: the default, gate step 4, the README; the v0.6.2 engine's parser takes `--batch 4`
  for the MX8 pack). **T2** is half recorded: the owner's restart came up with `KV pool: 66813 MiB,
  1448576 positions across the 4 slots (362144 a slot when all are full)`, every expert on the card;
  finished requests are still to be read. Then T3.
- **Plan 21** — Repin Basalt to `main` at `fb5945a` for Qwen4-35B-A3B: in progress, 3/5 tasks done (T1:
  the launchers pass the slot flag the image's engine takes; T2: image `cu1343-sm120-fb5945a` built, gate
  1–6 with 5b pass on it; T5: `./run-qwen4`, which serves since 2026-12-04); **T3** waits on the owner's boots of the other
  launchers. Then T4.
- **Plan 22** — FFmpeg runtime libs in the image: video input on: in progress, 0/4 tasks done (T1: the
  Dockerfile's four release-6 libs + a build-time ldconfig assertion, staged); next **T2**, **blocked on
  the owner**: the universe/size probe and `./build`. Then T3 (recreate, boot `./run-qwen4`, one video),
  T4 harvest. NVDEC/GPU decode is out of scope — video decodes on the CPU.
- **Plan 23** — Held-fence patch to the output parser: in progress, 3/5 tasks done (T1: `patches/0002`,
  gate step 2c, the README; T4: the upstream draft, in the plan's appendix, for the owner to file; T2: the
  owner's rebuild, image `1afdf20fb307` labelled with both patches, its venv runs the parser tests `OK`);
  **T3** is half recorded (the owner's `./run-qwen4` boot is on that image) and **blocked on the owner**:
  a client turn that calls tools. Then T5.
- **Plan 24** — Repin Basalt to v0.7.0: in progress, 2/4 tasks done (T1: pin at `bf55f01`, `patches/0002`
  retired, gate step 2c guards upstream's fence fix, image `cu1343-sm120-bf55f01` built with `0001` only, gate
  1–6 with 5b pass on it; T2: `./run-qwen4` serves the 2026-12-05 pack, 851 of 851 requests `end=stop`); next
  **T3** (Plan 23 to `abandoned/`), then T4. The other launchers are not booted on the image.
- **Plan 25** — Local patch: the start reads the pack once, front to back: in progress, 3/7 tasks done (T1: `./run`
  defaults to the Q6_K_XL pack, `./run-hy4` and `./preload` to the local Hy4-flash copy; T2: `patches/0003`,
  `BASALT_LOAD_ORDER=file` and `BASALT_LOAD_THREADS`, host-tested, not in an image yet; T3: `LOAD_ORDER=file` by
  default in every launcher, `LOAD_THREADS` to set the readers); T4 in progress: image `8d51390125eb` carries
  `0003`, gate passes on it; next **owner**: `scripts/loader-test` on the card, then T5, the boots.
- **Plan 26** — Repin Basalt to v0.7.1: in progress, 1/3 tasks done (T1: pin at `7f065b4`, image `1e7dd216ad92` =
  `cu1343-sm120-7f065b4` built by the owner with `0001` and `0003`, gate 1–6 with 5b pass on it). **T2** is one of four recorded: `./run-qwen4` serves on it
  (1,200 of 1,205 requests `end=stop`, read 2026-12-12); `./run`, `./run-ink` and `./run-hy4` have not booted on it. Then T3.
- **Plan 27** — Qwen4 drafts with its MTP layer by default (`DRAFTER=mtp` in `./run-qwen4`): in progress, 1/3 tasks done
  (T1: the knob, gate step 4, README; gate 1–6 with 5b pass on the v0.7.1 image; T2: the owner's boot of 2026-12-10 drafts with MTP,
  1,200 of 1,205 requests `end=stop`). Next **T3**, harvest and close.
- **Plan 28** — Repin Basalt to v0.7.3 and re-fit `patches/0003`: in progress, 1/3 tasks done (T1: pin at `fc721de`,
  `patches/0003` re-fitted (`50d67a10f116`), image `732d034309bb` = `cu1343-sm120-fc721de` built by the owner with both patches,
  gate 1–6 with 5b pass on it). **T2** is part recorded: `./run-qwen4` loads on it in file order with every share complete
  (2026-12-12) and served 1,221 requests by 2026-12-15; still needed, the pasted end of `scripts/loader-test`'s card run. Then T3.
- **Plan 29** — Repin Basalt to v0.8.0: in progress, 2/4 tasks done (T1: gate steps 2c, 5b and 6 work on both engines; T2: pin `bb70ebe`,
  the Dockerfile's venv from `uv.lock`, `patches/0003` re-fitted; the owner's image `cu1343-sm120-bb70ebe` built 2026-12-16, gate 1–6 with 5b
  pass on it, `server env ok`). **T3** is half recorded: `./run-qwen4` served 1,211 requests on that image in 36 h (1,208 `end=stop`,
  3 cancelled, median decode 570 tok/s; 2026-12-18). Still **the owner's**: `scripts/loader-test` on the card. Then T4.
- **Plan 30** — DeepSeek-V4.1-Flash launcher `./run-deepseek`: in progress, 2/4 tasks done (T1: the launcher, gate steps 1b, 2, 4,
  5, 5b, README; T2: `./run`, `./run-hy4`, `./run-ink` point a `deepseek41` pack at it; gate 1–6 pass on the `bb70ebe` image).
  Next **T3**, **the owner's** boot of `./run-deepseek` with a reply and a 10k+ token prompt. Then T4.
- **Plan 36** — Repin Basalt to `main` at `313e289` (v0.10.0 and 278 commits): in progress, 2/3 tasks done (T1: pin `313e289`, both
  patches re-fitted for context (`c5b322e36862`, `52c59f2526ea`), the owner's image `cu1343-sm120-313e289` built 2026-12-20, gate 1–6
  with 2c and 5b pass on it). T2: the owner's `./run-two` served 160 requests on each server, 319 of 320 `end=stop`. Next **T3**, harvest and close.
- **Plan 37** — Repin Basalt to v0.11.0 (`14a54d7`): in progress, 2/3 tasks done (T1: pin, the owner's image
  `cu1343-sm120-14a54d7`, gate 1–6 with 2c and 5b pass since Plan 38 T1; T2: the owner's `./run-two` served 734 requests on it,
  733 `end=stop`). Next **T3**, harvest and close.
- **Plan 39** — Repin Basalt to `main` at `d73479e` (v0.12.0 and 2 commits): in progress, 1/3 tasks done (T1: pin, both patches
  re-fitted, the owner's image `cu1343-sm120-d73479e`, gate 1–6 with 2c and 5b pass). Next **T2**, an owner boot on it.
- **Plan 40** — Hy4.1-flash launcher `./run-hy4.1-flash`: in progress, 1/3 tasks done (T1: launcher, pointers, gate). Next **T2**, the owner's
  boot with a prompt of 10,000 tokens or more. T4 (revision): `fp8` KV and a 2560 MiB reserve by default, after a refused picture; it waits on that boot too.

## Plans <!-- hp:plans -->

Keep **Notes** to ~25 words — the detail lives in the plan's tracker.

| Plan | Title | Depends on | Status | Notes |
|------|-------|-----------|--------|-------|
| 01 | Basalt Flash-Next container: pinned sm_120 image, `./run` on :8700 | — | done | `./run` boots the local DQ6_K pack in 40 s (4×262144) / 34 s (`--single`); all experts in VRAM; serves `cosmo-6000` on `cosmo.lan:8700`. → `completed/`. |
| 02 | Basalt vendor audit: leak / theft / keylog / phone-home in `vendor/basalt` | — | abandoned | 2026-11-16, at 5/15: the pin moved to `d3b7574`. Manifest, census and `posture.md` stand for `dc047a7`. → `abandoned/`; re-audit is Plan 09. |
| 03 | Basalt audit, runtime half: observed egress, exec and input capture | 01 | abandoned | 2026-11-16, never started: its target was the `dc047a7` image. → `abandoned/`; folded into Plan 09. |
| 04 | Basalt audit, engine bulk line-by-line: `src/kernels` + `src/core` + `include/` | 09 | pending | Was the deferred half of Plan 02 (~92k lines **at `dc047a7`**). Hypothesis only: paths and line counts must be re-derived at `d3b7574`, where model code moved to `src/models/<model>`. |
| 05 | Tune Basalt past the owner's defaults on this card | 01 | pending | Measured A/Bs: `basalt-probe` suggestions, `expert-profile-save`, `prefill-cpu-share`, `spec` depth, `kv` q4_0/k8v4; 4 slots vs `--single` under load. |
| 06 | `sm_120a` build A/B | 01 | pending | Basalt accepts `120a` but tests only `120`; build both, compare decode/prefill and output identity. |
| 07 | Boot from the defragmented NFS copy | 01 | pending | noir's pack now has 927 extents: does a boot from `/mnt/noir` load fast enough to retire `models.local/`? |
| 08 | Repin Basalt to v0.4.1 and rebuild the image | 01 | in-progress | `dc047a7` → `d3b7574` (v0.4.1 tag commit, 698 commits on). Owner builds and boots; T4 abandons Plans 02/03 and registers the re-audit. |
| 09 | Basalt vendor audit of the v0.4.1 pin `d3b7574`: static reading + runtime observation | 08 | pending | Row only, no plan file yet. Re-targets Plans 02 + 03; reuses `context/audit/scripts/` and the canary method; starts with tag signature + tree identity. |
| 10 | Repin Basalt to v0.5.0 and rebuild the image | 01 | in-progress | `d3b7574` → `ad274aa` (v0.5.0 tag commit, 206 commits on). Owner builds and boots. Plan 08's open rows and Plan 09's target left for later (owner, 2026-11-20). |
| 11 | Hy4-flash launcher: `./run-hy4` | 10 (T1's image) | abandoned | 2026-12-23: pack and launcher removed (Plan 38). `./run` passes Flash-Next's flags, which Hy4-flash refuses (`--ple-io`, `--kv int8`). Second launcher, per-pack flag check in the gate (step 5b), one owner boot. |
| 12 | Local patch: a switch that stops Basalt's `O_DIRECT` reads | 10 (T1), 11 | in-progress | `BASALT_BUFFERED_IO=1`, a 3-file patch applied in the image build; the launchers and `./preload` turn it on. Owner rebuild and one Hy4-flash boot from NFS. |
| 13 | Repin Basalt to v0.5.5 and rebuild the image | 10 (T1), 12 (T1) | in-progress | `ad274aa` → `ff0b978` (v0.5.5 tag commit, 177 commits on; a fifth model, Inkling 2 Mini). The patch fits unchanged. Owner builds and boots. |
| 14 | Inkling 2 Mini launcher: `./run-ink` | 13 (T1's image), 11 | in-progress | Third launcher, for the model v0.5.5 added: `--kv fp16`, no table flags; refuses a pack still downloading. Gate step 4 on synthetic packs until the real one lands; one owner boot. |
| 15 | Repin Basalt to v0.5.7 and rebuild the image | 13 (T1), 12 (T1), 14 (T1–T3) | in-progress | `ff0b978` → `400b411` (v0.5.7 tag commit, 251 commits and two releases on). `--gpu 0` is untouched by its multi-GPU break; the patch fits unchanged. Owner builds and boots. |
| 16 | Repin Basalt to v0.6.0: the pin, the build flag, the patch and the slot flag | 15 (T1), 12 (T1), 11, 14 | in-progress | `400b411` → `111b050` (289 commits on). `-DBASALT_MODELS` is required, `--slot-full-context` is gone, `patches/0001` no longer fits. New: an always-on request monitor on the open port. |
| 17 | Hy4-flash holds its Engram table in RAM: `--ple-io ram` in `./run-hy4` | 16 (T2's image), 11 | abandoned | 2026-12-23: pack and launcher removed (Plan 38). The engine takes the flag for Hy4-flash from v0.6.0. `PLE_IO=ram` by default, as `./run` has it; one owner boot from NFS without `./preload` — the boot Plans 11 and 12 also wait on. |
| 18 | Inkling 2 Mini on v0.6.0: refuse a pack its decode cannot run, then serve the MX8 pack | 16 (T2, T3's finding), 14 | done | The 0.5.5 pack (Q8_0 experts in layers 20–23) loads on v0.6.0 and fails every request: `./run-ink` reads the pack's `experts.layout` and refuses it. The MX8 pack (sha256 the card's) is the default and served on v0.6.0 on 2026-11-28, first seven requests `end=stop`. → `completed/`. |
| 19 | Repin Basalt to v0.6.2 and rebuild the image | 16 (T2), 12 (T1), completed 18 | in-progress | `111b050` → `9085245` (v0.6.2 tag commit, 507 commits and two releases on). The patch fits unchanged; no flag removed; two more models built. `./run-ink`'s pack-format words follow the engine. Owner builds and boots. |
| 20 | Inkling 2 Mini serves four slots by default: `PARALLEL=4` in `./run-ink` | 19 (T2's image), 14 | in-progress | Owner request. The slots share one KV pool; by the engine's own sizing all four reach 362,144 at once with every expert on the card. One owner boot. |
| 21 | Repin Basalt to `main` at `fb5945a` (Qwen4-35B-A3B) and rebuild the image | 19 (T2), 12 (T1), 20 (T1) | in-progress | `9085245` → `fb5945a`, unreleased, 499 commits on. `--parallel` became `--max-running`; launchers choose by image. Owner builds and boots. |
| 22 | FFmpeg runtime libs in the image: video input on | 21 (the Qwen4 pack it's proved on) | in-progress | The four release-6 libs Basalt dlopens (`libavformat60 libavcodec60 libavutil58 libswscale7`) + a build-time ldconfig assertion. Owner builds, recreates, boots Qwen4, sends one video. CPU decode; NVDEC out of scope. |
| 23 | Local patch: a fence the thinking left open does not turn the answer's tool calls into text | 21 (T2's image), 12 (T1) | in-progress | Qwen4's six tool calls reached Opencode as text: a `` ```" `` line in the thinking left a fence open and the parser carried it into the answer. `patches/0002` to `serve/frontend.py`, gate step 2c, an upstream draft. Owner rebuilds and boots. |
| 24 | Repin Basalt to v0.7.0 (`bf55f01`) for the new Qwen4 pack, and retire `patches/0002` | 21 (T2), 12 (T1), 23 (T1) | in-progress | The 2026-12-05 Qwen4 pack (`hc_fp8`, no `hc8`) does not load on `fb5945a`. v0.7.0 reads it; upstream fixed the fence leak (`d7a3f4e2d`), so `0002` goes and gate 2c guards the fix. |
| 25 | Local patch: the start reads the pack once, front to back (`BASALT_LOAD_ORDER=file`, `BASALT_LOAD_THREADS`) | 24 (T1's image), 12 (T1) | in-progress | The Q6_K_XL pack from NFS hit the 900 s start timeout at 54%: ~19k expert blobs read in profile order, ~70 MB/s. `patches/0003`, launcher knobs, owner boots at 8/4/2 readers. |
| 26 | Repin Basalt to v0.7.1 (`7f065b4`) and rebuild the image | 24 (T1), 12 (T1), 25 (T2) | in-progress | `bf55f01` → `7f065b4`, 133 commits on; a patch release: no flag removed, one added. `0001` and `0003` fit unchanged; their files are the same at both pins. Owner builds and boots. |
| 27 | Qwen4-35B-A3B drafts with its MTP layer by default: `DRAFTER=mtp` in `./run-qwen4` | 26 (T1's image), 24 (T1) | in-progress | Owner request after the pack gained Qwen's MTP weights of 2026-12-07; the card's numbers favour MTP on conversation and prose. `DRAFTER=dflash2` is the way back. One owner boot. |
| 28 | Repin Basalt to v0.7.3 (`fc721de`), re-fit `patches/0003`, and rebuild the image | 26 (T1), 12 (T1), 25 (T2, T4) | in-progress | `7f065b4` → `fc721de`, 653 commits and two releases on. No flag removed; `--max-running` now defaults to 1 (the launchers pass it). 0.7.2's loader labels broke `0003`: re-fitted. Owner builds and boots. |
| 29 | Repin Basalt to v0.8.0 (`bb70ebe`) and rebuild the image | 28 (T1), 12 (T1), 25 (T4), 27 (T1) | in-progress | `fc721de` → `bb70ebe`, 598 commits on. `requirements.txt` is gone: the build makes the venv with uv. `0003`'s test re-fitted; gate 2c, 5b, 6 follow the engine. No launcher default moves. |
| 30 | DeepSeek-V4.1-Flash launcher: `./run-deepseek` | 29 (the `bb70ebe` image), 14 | in-progress | Owner request. Fifth launcher, `deepseek41` only: `--kv fp8 --ple-io direct`, 4 × 400000. The 260 GB pack is on NFS; its 103 GiB Engram table stays there. One owner boot. |
| 31 | Repin Basalt to v0.9.0 (`e013a79`), re-fit `patches/0001` and `patches/0003`, and rebuild the image | 29 (T2), 12 (T1), 25 (T4) | done | `bb70ebe` → `e013a79`, 418 commits on. No flag removed, `uv.lock` unchanged; upstream's own includes and a new test case moved one hunk of each patch. T4 (revision): → `main` `0a44663`, 45 more, patches unchanged. T5 (revision): → `main` `ae6bfba` (v0.10.0 and 2), 178 more, patches unchanged. Owner builds and boots. Closed 2026-12-19 on `ae6bfba` (v0.10.0); `loader-test`'s card cases skipped on the owner's word (Follow-up). |
| 40 | Hy4.1-flash launcher: `./run-hy4.1-flash` | 39 (T1), 32 | in-progress | Owner request. `hy4flash` packs, the Engram table in RAM, 4 slots of up to 400000 tokens, `fp8` KV and a 2560 MiB reserve (T4). Owner boots. |
| 39 | Repin Basalt to `main` at `d73479e` (v0.12.0 and 2 commits), re-fit both patches, and rebuild the image | 37 (T1), 12 (T1), 25 (T4) | in-progress | `14a54d7` → `d73479e`, 1145 commits on: the first engine with Hy4.1-flash. No flag a launcher passes is gone. Owner builds and boots. |
| 38 | Remove `./run-hy4-flash`; let the gate check launchers whose pack is not on disk | 37 (T1), 34 | done | Owner request, after deleting four packs. The other launchers stay; the gate checks three of them on stand-in packs the engine's parser accepts. |
| 37 | Repin Basalt to v0.11.0 (`14a54d7`) and rebuild the image | 36 (T1), 12 (T1), 25 (T4) | in-progress | `313e289` → `14a54d7`, 402 commits on. No flag removed; both patches apply unchanged. No launcher default moves. Owner builds and boots. |
| 36 | Repin Basalt to `main` at `313e289` (v0.10.0 and 278 commits), re-fit both patches, and rebuild the image | 31 (T5), 12 (T1), 25 (T4) | in-progress | `ae6bfba` → `313e289`. No flag removed; upstream moved the POSIX `DirectFile` into its own file, so both patches re-fitted for context alone. |
| 35 | `./run-two`: Muse Glimmer 1.5 on :8700 and Qwen4-35B-A3B on :8710, one card | 33, 34, 31 (T5) | done | Owner request. Both through the launchers' env knobs; `--kv-pool full` on both so neither grows into the other's VRAM; Muse first. About 81 of 96 GiB by the recorded starts. Closed 2026-12-19: 83.7 of 95.6 GiB, flat under both at once; tool calls on both. |
| 34 | Rename the launchers to the models' full names | 33 (T2) | done | Seven `git mv`s (`./run` → `./run-qwen3.8-flash-next`, … `distilled.md` has the map), the live references and the gate; 41 dry-run captures equal before and after with the names mapped back. Earlier plans keep the old names. |
| 33 | Muse Glimmer 1.5 launcher: `./run-muse` | 31 (T5, the `ae6bfba` image), 32 | done | Owner request. Seventh launcher, `museglimmer` only: `--kv int8`, 6 × 1048576, effort xhigh, the pack's sampling (`top_k 64`), DFlash 2 drafter. 19.3 GB pack on NFS. Closed 2026-12-19: 16.3 GiB on the card, tool calls parse. |
| 32 | Mistral 5 Nano Preview launcher: `./run-m5` | 31 (T1, the `e013a79` image), 30 | done | Owner request. Sixth launcher, `mistral5` only: `--kv fp8`, 6 × 1048576, effort max, Mistral's sampling (`top_k 0`). 59.2 GB pack on NFS; experts should all fit the card. One owner boot. Closed 2026-12-19: every expert on the card at 1M × 6, tool calls parse, effort max kept. |

## Dependency Chain <!-- hp:chain -->

```text
completed/01_flashnext_container ──(recipe, ./build, ./run; feeds 05, 06, 07)── 08_basalt_repin_v041 ──(the pin at T2)── 10_basalt_repin_v050
                                                                                      │
                                                                  09 (audit of d3b7574, row only)
                                                                                      │
                                                                             04_audit_engine_bulk
10_basalt_repin_v050 ──(the v0.5.0 image, built at T1)── 11_hy4flash_launcher ──(the NFS stall at T3; ./preload)── 12_buffered_io_patch
10_basalt_repin_v050 ──(the pin at T1)── 13_basalt_repin_v055 ──(patches/0001 must fit the new pin)── 12_buffered_io_patch
13_basalt_repin_v055 ──(the v0.5.5 image, the first with inkling2)── 14_inkling_launcher ──(shaped after)── 11_hy4flash_launcher
13_basalt_repin_v055 ──(the pin at T1)── 15_basalt_repin_v057 ──(patches/0001 must fit; ./run-ink's gate checks)── 12_buffered_io_patch, 14_inkling_launcher
15_basalt_repin_v057 ──(the pin at T1)── 16_basalt_repin_v060 ──(re-fits patches/0001; edits run, run-hy4, run-ink)── 12_buffered_io_patch, 11_hy4flash_launcher, 14_inkling_launcher
16_basalt_repin_v060 ──(the v0.6.0 image: the first engine with --ple-io for Hy4-flash)── 17_hy4_ple_io_ram ──(edits run-hy4; its boot is theirs too)── 11_hy4flash_launcher, 12_buffered_io_patch
16_basalt_repin_v060 ──(the pin at T2)── 19_basalt_repin_v062 ──(patches/0001 must fit; run-ink's format words)── 12_buffered_io_patch, completed/18_inkling_mx8_pack
19_basalt_repin_v062 ──(the v0.6.2 image)── 20_inkling_four_slots ──(edits run-ink and its gate checks)── 14_inkling_launcher
19_basalt_repin_v062 ──(the pin at T2)── 21_basalt_repin_main_qwen4 ──(the slot flag in every launcher)── 20_inkling_four_slots
21_basalt_repin_main_qwen4 ──(the fb5945a image; serve/frontend.py at that pin)── 23_tool_call_fence_patch ──(patches/, the Dockerfile step, ./build's fit check)── 12_buffered_io_patch
21_basalt_repin_main_qwen4 ──(the pin at T2)── 24_basalt_repin_v070 ──(retires patches/0002, reworks gate 2c; patches/0001 must fit)── 23_tool_call_fence_patch, 12_buffered_io_patch
24_basalt_repin_v070 ──(the bf55f01 image and pin)── 25_load_in_file_order ──(patches/, ./build's fit check; edits run, run-hy4, run-ink, preload)── 12_buffered_io_patch
24_basalt_repin_v070 ──(the pin at T1)── 26_basalt_repin_v071 ──(patches/0001 and 0003 must fit)── 12_buffered_io_patch, 25_load_in_file_order
26_basalt_repin_v071 ──(the pin at T1)── 28_basalt_repin_v073 ──(patches/0001 must fit; re-fits patches/0003, uses scripts/loader-test)── 12_buffered_io_patch, 25_load_in_file_order
28_basalt_repin_v073 ──(the pin at T1)── 29_basalt_repin_v080 ──(patches/0001 must fit; re-fits patches/0003, edits scripts/loader-test)── 12_buffered_io_patch, 25_load_in_file_order
29_basalt_repin_v080 ──(the bb70ebe image)── 30_deepseek_launcher ──(shaped after; edits run, run-hy4, run-ink)── 14_inkling_launcher
26_basalt_repin_v071 ──(the v0.7.1 image)── 27_qwen4_mtp_drafter ──(edits run-qwen4 and its gate checks)── 21_basalt_repin_main_qwen4
16_basalt_repin_v060 ──(T3: the 0.5.5 Inkling pack fails on v0.6.0)── completed/18_inkling_mx8_pack ──(edits run-ink and its gate checks)── 14_inkling_launcher
abandoned/02_basalt_vendor_audit, abandoned/03_basalt_audit_runtime ──(method, scripts, posture.md)──▶ 09
```
*2026-11-16:* Plans 02 and 03 audited `dc047a7`; Plan 08 moved the pin, so both are abandoned and Plan 09
inherits their method. *(The 2026-11-05 chain, with 03 gating 02's verdict, is in git history.)*

## Backlog Rationale <!-- hp:backlog -->

- **02 — Vendor audit.** *(Abandoned 2026-11-16; kept for the reasoning Plan 09 inherits.)* The owner asked whether the vendored engine does anything beyond being a
  nice LLM server. Recon (2026-11-05) says clean and security-conscious; the plan's job is to make
  that *provable* rather than plausible — a manifest so coverage is countable and a planted-canary
  census so "the grep found nothing" cannot be laundered into "audited".
- **03 — Runtime half.** *(Abandoned 2026-11-16, never started; kept for the same reason.)* Every static method has the same blind spot (`dlopen`+`dlsym`, raw
  `syscall()`, venv C extensions opening their own sockets); only observed syscalls and network
  state close it. Split from 02 deliberately: Standing Constraints make it owner-run and Plan 01 is
  already stalled on owner boots, so the code verdict must land without inheriting that stall.
  *2026-11-05 re-scope:* pulled forward. The stall it was split off to avoid is gone — the image for the pin exists and docker is reachable from an agent shell — and it is the most direct answer to "phones home" and "keylogs".
- **04 — Engine bulk.** 125k lines of C++/CUDA cannot be read line-by-line in one plan at honest
  adversarial speed. Owner chose boundary-first now, this later (Plan 02 § Scope, dated 2026-11-05),
  so the deferral is a numbered plan rather than an invisible gap.
- **08 — Repin to v0.4.1** (owner request, 2026-11-16). The pin was `main` on 2026-11-04; upstream has
  since released 0.3.0–0.4.1 (multi-model engine, new RAM plan, a dense 27B). A pin change is a plan by
  `RULES.md`'s first table: flags can vanish without shims, so the bump is proven by gate steps 5–6 on the
  new image and by an owner boot, not by the build finishing.
- **10 — Repin to v0.5.0** (owner request, 2026-11-20). Upstream released 0.5.0 on 2026-11-19: a fourth
  model (Hy4-flash) and shared-engine cache work; its notes say no flag or config key was removed or
  renamed. Still a plan by `RULES.md`'s first table, proven the same way as Plan 08: gate steps 5–6 on
  the new image and an owner boot. Plan 08 is still open beneath it and Plan 09's row still names
  `d3b7574` — the owner's call to settle both later (Plan 10 tracker, Follow-ups).
- **11 — Hy4-flash launcher** (owner request, 2026-11-20). The owner ran the new `Hy4-flash-NVFP4` pack
  through `./run` and the server refused `--ple-io`: engine flags are per model, and gate step 5 checks a
  name against the whole binary. A new launcher profile is a plan by `RULES.md`'s first table. Depends
  on Plan 10 only for its image (T1, done); it does not wait for Plan 10's boots.
- **12 — Buffered-io patch** (owner request, 2026-11-20). Plan 11's first boot stalled because Basalt
  reads with `O_DIRECT`, so cosmo's page cache never holds the Engram table and every lookup went to
  noir's disks. The owner asked for a switch, off in the engine by default and on in our launchers. It
  is the project's first carried patch: a Dockerfile change and a launcher default, both plans by
  `RULES.md`'s first table. Its boot (T4) is also the boot Plan 11 T3 is blocked on.
- **14 — Inkling 2 Mini launcher** (owner request, 2026-11-21, while the pack was still downloading). v0.5.5
  added the model and Plan 13 built it; neither launcher's flags are its own. A new launcher profile is a plan
  by `RULES.md`'s first table. Depends on Plan 13 only for its image (T1, done). The launcher and its gate
  checks land before the pack does, on packs the gate writes itself; the real pack joins at T3.
- **13 — Repin to v0.5.5** (owner request, 2026-11-21: "repin to this version so I can build and publish").
  Upstream released 0.5.5 on 2026-11-21: a fifth model (Inkling 2 Mini) and shared-engine work; its notes
  say no flag or config key was removed or renamed. The first repin with a carried patch: the three files
  `patches/0001` touches are the same blobs at both pins. Proven as Plans 08 and 10 were: gate steps 5, 5b
  and 6 on the new image and an owner boot per launcher. Plans 08, 10, 11 and 12 stay open beneath it.
- **36 — Repin to `main` `313e289`** (owner request, 2026-12-20: "repin to latest 313e289…"). Plan 31 closed, so a new plan;
  it follows Plan 31 T1 (pin and re-fit in one commit, the owner builds, gate 1–6 on the image).
- **35 — Two servers on one card** (owner request, 2026-12-19: "Lets make a ./run-two script that launches muse and qwen4 at 400k
  tokens"). The ports were never the problem (`PORT`, `NAME`, `ALIAS`); two KV pools growing into one card's free VRAM are.
- **34 — Launcher names** (owner request, 2026-12-19: "I like these new names... do it"). `./run` was Flash-Next's but read as the
  generic one; the rest were nicknames. Full model names, no quant. A many-file change with a gate edit, so a plan.
- **33 — Muse Glimmer 1.5 launcher** (owner request, 2026-12-19: "make a ./run-muse", with the pack's model card). Basalt serves
  `museglimmer` from 0.10.0 (Plan 31 T5). Dense, KV fp16/fp8/int8/nvfp4, effort low/medium/high/xhigh, no `--ple-io`: none of the
  other launchers' flags, so a launcher of its own, shaped after `./run-m5`.
- **32 — Mistral 5 Nano launcher** (owner request, 2026-12-18: "Make a ./run-m5 that will run this model optimally"). Basalt serves
  `mistral5` from 0.9.0 (Plan 31). Its flags are none of the other launchers' (no `--ple-io`, `--kv` fp8/int8, effort low/high/max),
  so it is a launcher of its own, shaped after `./run-deepseek`. A new launcher profile is a plan by `RULES.md`'s first table.
- **31 — Repin to v0.9.0** (owner request, 2026-12-18: "repin to 0.9.0"). Upstream released it that day: Mistral 5 Nano, long
  conversations that resume at any length, no 45 % RAM cap on the page-locked expert copy on native Linux. Pin plus two one-line
  patch re-fits; proven as Plan 29 was, by the gate on the new image and an owner boot.
- **30 — DeepSeek-V4.1-Flash launcher** (owner request, 2026-12-16: "make a ./run-deepseek that uses the deepseek model I've
  downloaded"). Basalt has served `deepseek41` since 0.3.0; the owner's 1214 UD-IQ1_M pack is the first here. `./run` would start it
  with Flash-Next's flags. A new launcher profile is a plan by `RULES.md`'s first table; it needs Plan 29's image and one boot.
- **29 — Repin to v0.8.0** (owner request, 2026-12-15: "Reping to 0.8.0"). Upstream released it that day: for Qwen4, prompt lookup
  that skips the drafter at window 8, MTP drafts kept in their slot's store, finite int8 KV scales. Not a pin-only repin: the
  server's packages moved to `uv.lock`, the start now checks them, and `--gpu-plan` needs a card, which gate step 5b does not give it.
- **28 — Repin to v0.7.3** (owner request, 2026-12-12: "repin to 0.7.3"). Upstream released 0.7.2 on 2026-12-08 and
  0.7.3 on 2026-12-10: Qwen4 decode and batching work, an 8-bit Qwen4 pack, parked conversations page-locked. No flag
  is removed, but 0.7.2 gave the loader named parts and a host label, and `patches/0003` stopped applying: the pin and
  the re-fitted patch move together, proven by `loader_test`, the gate on the new image and an owner boot.
- **24 — Repin to v0.7.0** (owner request, 2026-12-05: "0.7.0 JUST released! Lets repin to 0.7.0 now!"). The
  Qwen4 pack published that day stores FP8 hyper-connections (`hc_fp8`) where `fb5945a` requires `hc8`, so it
  does not load; the model card says 0.7.0 or later. Upstream's `d7a3f4e2d` fixed the leak `patches/0002` patched.
- **21 — Repin to `main` for Qwen4** (owner request, 2026-12-04: "pin to latest commit on master"). The
  Qwen4-35B-A3B pack needs Basalt 0.7.0, "`main` until 0.7.0 is out". `main` removed `--parallel`, which every
  launcher passes, so the launchers change before the pin does.
- **20 — Inkling four slots** (owner request, 2026-12-02: "make it 4 slots by default"). One slot was Plan
  14's choice at v0.5.5, before upstream batched Inkling; from v0.6.0 its slots share one KV pool and
  each can reach the whole context. A launcher default is a plan by `RULES.md`'s first table; one boot.
- **18 — Inkling on v0.6.0** (the owner's pasted crash loop, 2026-11-28). Plan 16's first boot: the pack
  loads, every request fails. The cause is in the pack's own layout section, readable in 791 bytes before
  anything starts, so the launcher gets a check; the real fix is upstream's current pack, which is the
  owner's download. A launcher refusal and a default pack are plans by `RULES.md`'s first table.
- **17 — Engram table in RAM** (owner request, 2026-11-28: "Yes add --ple-io ram to ./run-hy4"). Plan 11's
  boot stalled because Hy4-flash could only read its 59 GiB table row by row from the pack; Plan 12's patch
  and `./preload` worked around that through page caches. v0.6.0 gives the model the flag Flash-Next always
  had. A launcher default is a plan by `RULES.md`'s first table; it needs Plan 16's image and one boot.
- **16 — Repin to v0.6.0** (owner request, 2026-11-28: "repin to 0.6.0"). Upstream released 0.6.0 that day:
  two more models, Inkling 2 Mini at 64 slots on a shared KV pool, Arm64. Not a pin-only repin: the
  configure now requires `-DBASALT_MODELS`, `--slot-full-context` is removed (for our two models without a
  pool its behaviour is now the only one), and upstream rewrote the `DirectFile` open our patch edits. One
  plan because none of the four changes passes the gate without the others.
- **15 — Repin to v0.5.7** (owner request, 2026-11-25: "0.5.5 has been working well lets repin to 0.5.7").
  Upstream released 0.5.6 and 0.5.7 on 2026-11-23: slot batching on every model, faster Inkling prompts, a
  Hy4-flash output fix, then three settings (`gpu`, `gpu-mode`, `gpu-share`) that replace each model's
  multi-GPU logic — breaking for configs that name several cards, not for `--gpu 0`. Proven as Plan 13 was.
- **09 — Audit of the v0.4.1 pin** (registered 2026-11-16 at Plan 08 T4, owner decision). The built
  engine is now unaudited: Plan 02 read none of `d3b7574`. What carries over is method, not results — the
  manifest-then-census shape, the planted canaries, `context/audit/scripts/` (which hard-code the old pin
  and Plan 02's path and must be re-targeted first), and Plan 03's design for watching a boot on a
  no-egress network. First tasks: fetch the `v0.4.1` tag and check its signature, compare the pin's tree
  with GitHub's tree object (`high_level.md` § *Attesting the Basalt pin `dc047a77`*), rebuild the
  manifest. `audit/posture.md`'s action list (the LAN-open port with no API key) needs no re-audit to act on.
- **05–07 — Plan 01's follow-ups** (registered at its close, 2026-11-04). 05: the defaults are the
  owner's choices, not measured winners (ordering principle: boot before tune). 06: `120a` is accepted
  but untested upstream. 07: the NFS crawl was fragmentation + `O_DIRECT`; noir's copy is now
  defragmented, so the local copy may be unnecessary.

<!-- Add these sections when they earn their place:

## Dependency Chain
```text
01_foundation
    ├── 02_feature_a
    │     └── 04_feature_c
    └── 03_feature_b
```

## Milestones
- After **01**: <an observable capability, phrased so it can be checked>.

## Execution Order
1. <which plans, in what order, and what may run in parallel>

## Backlog Rationale
- **NN — Title.** Why it exists and what it is blocked on, so whoever picks it up starts with context.
-->

## Abandoned / Superseded <!-- hp:abandoned -->

| Plan | Reason | Superseded by | Date |
|------|--------|---------------|------|
| 02 — Basalt vendor audit | Owner decision at the repin (Plan 08). The pin moved from `dc047a7` to `d3b7574` (v0.4.1): 698 commits between them, most of `src/` moved into per-model folders, two models added. The 862-file manifest, the census and the 5 finished tasks (T0–T3, T13) describe a tree we no longer build; finishing the read would audit code the server does not run. Not a failure of method. `audit/posture.md` still applies. | Plan 09 | 2026-11-16 |
| 03 — Basalt audit, runtime half | Same decision. Never started; it was to observe the `dc047a7` image, which is now only the rollback image. | Plan 09 | 2026-11-16 |
| 11 — Hy4-flash launcher | Owner decision: the pack was deleted, so the launcher went. Not a failure: it served short prompts from NFS; the long-prompt boot (T3) never came. `pack_arch`, gate step 5b and `./preload` stay. | Plan 38 | 2026-12-23 |
| 17 — Hy4-flash Engram table in RAM | Same decision. `--ple-io ram` was passed by the launcher but never booted. | Plan 38 | 2026-12-23 |

*(Record the reason. A plan dropped without one gets re-attempted six months later by someone who
doesn't know it failed.)*

## Standing Constraints <!-- hp:constraints -->

- **The owner runs every long or GPU step** (the convention in `../ninfer` and `../vllmcustom`,
  carried here at init 2026-11-04): the image build, the pack download, every boot and every
  bench. Agents write the scripts, verify them with the gate and dry runs, and record what the
  owner pastes. A task whose behavior is runtime-only is not `done` until the owner has run it.
- **No `sudo` anywhere; everything runs as yourself over plain `docker`.** Containers run as
  uid/gid `1000:1000`. Never wrap a script in anything that scrubs the environment (`env -i`, a
  login shell). Same contract as `../vllmcustom` (its `context/distilled.md`).
- **One server on `:8700` at a time.** `../vllmcustom` (container `vllm`), `../ninfer` and
  `../ignis` all serve there; stop the running one before booting Basalt. The one sanctioned pair on the
  card is `./run-two` (Plan 35, 2026-12-19): Muse on `:8700`, Qwen4 on `:8710`, both `--kv-pool full`.
- **One Blackwell card.** GPU 0 is the RTX PRO 6000 (sm_120, 96 GiB); GPU 1 is an RTX 4060
  (sm_89) that Basalt cannot use — the container sees GPU 0 only. Host RAM is 125 GiB, the tier
  for experts that do not fit in VRAM (`nvidia-smi`, `free -g`, 2026-11-04).

---

Completed plans move to `completed/`, abandoned ones to `abandoned/` (RULES.md Rule C). When this
file passes ~30 KB, move the narrative of fully closed series to `completed/SERIES_ARCHIVE.md` and
leave one summary row per series here.
