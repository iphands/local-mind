# Distilled — confirmed facts for basalt

Compact, confirmed learnings: formats, protocols, tool/library behavior, measured limits. Read
before new work; add an entry whenever something is confirmed — **above the `## Open Questions`
section**, which always stays last. Keep it dense.

**Provenance discipline:** every entry carries a tag — `[SOURCE]` (upstream code, cite
`path:line`), `[DOC]` (documentation), `[REPO]` (this repo's own code/config), `[LIVE YYYY-MM-DD]`
(observed on a running system). **Do not upgrade a tag without doing the work.**

<!-- Entry shape:

## <Topic — the rule in one line> [TAG][TAG]

- The fact, stated so it can be checked.
- The evidence: command + verbatim output, or `path:line`.
- What it means for this project.
-->

## Basalt loads only Qwen3.8-Flash-Next, from single-file `.basalt` packs [DOC 2026-11-04]

- Basalt (jesdga95/basalt, a fork of Strata, MIT) is "a local inference engine for the
  **Qwen3.8-Flash-Next** mixture-of-experts model" (`README.md` at `bbf2f5bb7`). A pack is one
  `.basalt` file: weights, tokenizer, MTP drafter, 8-bit hyper-connection copies, vision
  projector. Expert profiles ship with the engine (`data/profiles/qwen4exp-48x512.prof`), keyed
  `<general.architecture>-<block_count>x<expert_count>` (`docs/model-file.md:83`).
- Ready packs: HF `jesdga/Qwen3.8-Flash-Next-Basalt` — `Qwen3.8-FN-NVFP4-DQ6_K` (default, faster),
  `-NVFP4-DQ8` (~7% slower on prose, lower KLD), `-UD-Q4/5/6_K_XL`, `-Q8_0`, `-GSQ-RCO-*`.
- **Not loadable:** `models/vllm/jesdga/Qwen3.8-27B-QUASAR-DFlash2-nvfp4-NInfer/qwen3_8_27b_quasar.ninfer`
  (19,624,516,612 bytes) — a dense Qwen3.8-27B artifact for NInfer (its `README.md`:
  `library_name: ninfer`, tested at NInfer `d44ab584`). Same HF author, different engine. It belongs
  in `../ninfer`.
- No `.basalt` file exists under `/mnt/noir/scratch/ai/llm/models` yet
  (`find … -iname '*basalt*'`, 2026-11-04).

## Building Basalt: CUDA 13, sm_120, CMake ≥ 3.24, GCC ≥ 13, Python ≥ 3.10; nothing fetched [DOC 2026-11-04]

- Requirements: Linux x86-64 with AVX2 (AVX-512 used when present), compute capability 12.0,
  CUDA 13, CMake 3.24+, GCC 13+ (`bbf2f5bb7` "docs: the Linux build needs GCC 13 or newer"),
  Python 3.10+ (`README.md`).
- Build: `cmake -S . -B build -DCMAKE_BUILD_TYPE=Release && cmake --build build -j` →
  `bin/basalt`, `bin/basalt-bench`, `bin/basalt-probe`, `bin/basalt-vision`. Server deps:
  `pip install -r requirements.txt` (pinned: numpy, jinja2, regex, pillow, psutil, …).
- "The build needs nothing outside this repository and fetches nothing" (`docs/building.md`).
- An install or container image **ships `data/` with the binaries, `serve/` and `tools/`**
  (`docs/building.md`); `--expert-profile FILE` names the profile explicitly (0.2.1).
- `basalt-vision` is built for one card at configure time (`-DCMAKE_CUDA_ARCHITECTURES=<cc>`,
  `docs/running.md:247`).
- Releases: tags `vX.Y.Z`, no binaries; 0.2.1 on 2026-11-03. Upstream keeps **no shims**: a
  removed or renamed flag is just an unknown-flag error (`AGENTS.md`, changelog index).

## Serving: `bin/basalt serve --config basalt_config.json`, binds 127.0.0.1 by default [DOC 2026-11-04]

- Config shape (`README.md`): `{"server": {"model": "<pack>", "gpu": "0", "port": 8080},
  "engine": {"expert-cache": "auto", "prefill": "auto", "kv": "int8", "resident-experts": true}}`.
  Every setting: upstream `docs/configuration/index.md`.
- "The server listens on 127.0.0.1 by default" — inside a container that means unreachable from
  the host unless it binds `0.0.0.0` or the container uses host networking.
- OpenAI- and Anthropic-compatible API plus a web UI/stats page (`serve/`).
- Experts that do not fit in VRAM live in system RAM (optionally a second Blackwell GPU as a peer
  tier). `--gpu auto` uses every visible Blackwell GPU (`docs/building.md`).

## DQ6_K pack on this card: every expert fits in VRAM; 40 s boot from local NVMe [LIVE 2026-11-04]

- Boot 3 (`./run` default: 4 slots × 262144, `kv int8`, `vision dynamic`, pack in `models.local/`):
  `loaded 67.8GiB 40.1s cuda0=67.8GiB` at ~2.7 GB/s; `expert cache 24576 slots, 63.29 GiB of VRAM` —
  48 layers × 512 experts, **all of them** (start warning: `the device-planned MoE tail is off: every
  expert is resident`). *Fixed 2026-11-04 (T7): this line first said "so the decode never touches the
  CPU tier" — wrong.* A RAM copy sits beside the cache (`resident RAM: 22.81 GiB of experts in RAM`)
  and served `201337 blobs` over boot 3's life: the experts whose slots the elastic KV borrows. The
  5950X's AVX2-only CPU path is used only for those.
- The 4 full-context slots: `kv 1.5/15.2GiB cuda0 elastic slots=4` — 4096 cells per session backed at
  start; the other 13.73 GiB is the expert cache's last 5,334 slots, taken back as long conversations
  grow (up to 22% of the experts then run on the CPU).
- GPU 0 idle after load: 73,091 / 97,887 MiB, 73 W. One short reply: 320.7 t/s, 74% drafts accepted,
  TTFT 0.1 s (one run — not a benchmark).
- The local copy loaded fine although cosmo's `/home` (`compress-force=zstd:1`) stored 464,061 of its
  555,406 extents compressed.
- `--single` (boot 4): `loaded 67.8GiB 34.4s`; still all 24,576 slots / 63.29 GiB in VRAM;
  `kv 0.7/4.0GiB cuda0 elastic` (32,768 cells backed; the other 3.30 GiB = the cache's last 1,284 slots);
  `resident RAM: 12.38 GiB`. Client traffic on it: a 26,676-token prompt read at 9,842 t/s, then 9,304
  tokens at 357 t/s, 67% drafts accepted (one request each; not a benchmark).
- `docker stop basalt` → 2.3 s, VRAM freed (SIGTERM handled).

## Basalt loads weights with `O_DIRECT`, and there is no switch [SOURCE][LIVE 2026-11-04]

- `include/basalt/core/direct_upload.hpp:1-6` at `dc047a77`: a load phase copies file ranges to VRAM
  through block-aligned `O_DIRECT` reads into pinned staging buffers (falls back to buffered reads
  only when the filesystem refuses `O_DIRECT`; NFS accepts it). `src/platform/direct_file.cpp:384`
  opens with `O_RDONLY | O_DIRECT`. No CLI flag or env var turns it off (`getenv` in `src/`:
  `CUDA_VISIBLE_DEVICES`, `CUDA_MODULE_LOADING` only).
- Live: boot 2 of the DQ6_K pack from `/mnt/noir` (NFS 4.2/RDMA) showed 6 engine threads in
  `nfs_file_direct_read` and a load of ~5–10 MB/s. Buffered `dd` of the same file measured 28.9 MB/s
  during the boot, so the NFS link was slow too that evening (not separated — Plan 01 tracker).
- Means: expect basalt boots from NFS to be slow; local NVMe is the layout upstream targets.
- **Cause on noir (2026-11-04, read-only over `ssh helper@noir.lan`):** `/main` is btrfs on a 14.6 TB
  PERC H710P virtual disk of **spinning** drives (`rotational=1`, `read_ahead_kb=128`); the pack had
  **131,723 extents**, almost none physically adjacent (125,506 ≤ 1 MiB), from a parallel, out-of-order
  download — so a cold read is ~125k seeks, worse with Basalt's six readers. With the file in noir's
  page cache, direct reads from cosmo ran 749 MB/s (16 MiB) / 164 MB/s (1 MiB). The owner then ran
  `btrfs filesystem defragment -v -f -t 128M` → **927 extents** (128 MiB is btrfs's max extent; ~980
  is the floor). `+m` was already set; 615 compressed extents (~77 MB) remain, as defrag without `-c`
  leaves compressed extents alone.

## The built image: `iphands/basalt-blackwell:cu1343-sm120-dc047a7` [LIVE 2026-11-04]

- Owner build (Plan 01 T4): 3.42 GB, `ai.basalt.ref=dc047a77…`; Basalt's compile is 507 ninja steps
  (≈ 420 s at `JOBS=16`, 0 warnings) — `BUILD_TESTING=OFF` still builds the parity programs, but
  only `bin/` ships. `bin/basalt` is 94.1 MB.
- `bin/basalt --help` and `serve.server --help` run with **no GPU** (`--network none`, no `--gpus`),
  so flag checks need no card.
- `basalt serve --mock-engine` runs the whole server with a scripted engine and no model or GPU —
  the cheapest end-to-end check of the image layout, the Host check and the alias.

## Host check and alias behave as documented [LIVE 2026-11-04]

- With `--host 0.0.0.0 --allowed-host cosmo.lan --allowed-host cosmo`: `Host: cosmo.lan:8700`,
  `cosmo:8700`, `localhost:8700` → 200; `evil.example:8700` → **403** (mock engine, T4).
- With `--alias cosmo-6000`, `/v1/models` lists only `cosmo-6000`; a chat naming `claude-heavy` →
  **404**.
- The start line prints `ready http://127.0.0.1:8700/v1` even when bound to `0.0.0.0`; the
  `network` line gives the container address. Without `--api-key`:
  `[server] warning  no api key, open to the network (--api-key KEY)`.
- `docker stop` ends the server in < 1 s (SIGTERM handled; `serve/server.py:301`).

## Image build inputs: BuildKit honors `Dockerfile.dockerignore`; the runtime base has no Python [LIVE 2026-11-04]

- The build context is `vendor/basalt`, which has no `.dockerignore`. BuildKit reads
  `<Dockerfile>.dockerignore` beside the `-f` Dockerfile: with ours, the context is 11.75 MB and
  holds no `.git` (scratchpad probe build, Plan 01 T2 Evidence).
- `nvidia/cuda:13.4.3-runtime-ubuntu24.04@sha256:f58bd7a0…` has no `python3`; apt's candidate is
  3.12.3 (`python3`, `python3-venv`). The devel base: cmake 3.28.3, g++ 13.2.0, ninja 1.11.1,
  nvcc 13.4.92 — all above Basalt's minimums.
- `PREFLIGHT_ONLY=1 ./build` → `preflight ok` at `dc047a77`; `docker build --check` sends no context.

## This host: one sm_120 card, and one Basalt server per card [LIVE 2026-11-05][REPO]

- Booting a second server on GPU 0 is not possible while one runs, in **any** mode: the load is the
  expert cache, and `--single` shrinks KV slots, not the cache. Read on the owner's live server:
  `expert_slots_primary 24576`, `expert_cache_primary_mib 64806`, `arena_mib 23353`, against
  `vram_free_mib 24435`; `nvidia-smi` showed 77,117 / 97,887 MiB used. Consequence for plans: a
  comparison of two modes is **sequential** — stop, load, measure, stop, load — never concurrent.
- `./run` enforces it before docker starts: `refuse_busy "$PORT" vllm ninfer ignis basalt` (`run:96`),
  so a clashing boot exits 1 with `## busy:` and touches nothing. In `DRY_RUN` it *reports* the clash
  instead of refusing (`run:92-97`) — which makes `DRY_RUN=1 ./run` the port oracle for this project.
- Expert residency at 4×262144 is **tiered, not "all in VRAM"**: a 24,576-slot / 63.29 GiB primary cache
  resident on cuda0 (`expert cache 24576 slots, 63.29 GiB of VRAM`) *and* `resident RAM: 22.81 GiB of
  experts in RAM, 0 exchanged with the VRAM tier`; `basalt verify: warning: the device-planned MoE tail
  is off: every expert is resident`. No starvation warning at 4 slots, and the extra slots are cheap:
  `--batch 4: 0.12 GiB of KV cache and state per slot (262144 tokens), 0.49 GiB in all; the slots beyond
  the solo one take 0.37 GiB of VRAM on CUDA0 that the expert cache would otherwise hold`.
- **Provenance limit on the three bullets above**: they were read from the **owner's running
  daily-driver** on 2026-11-05 (`/metrics` + its `engine.log`), launch provenance unconfirmed — the
  card held three `--batch 4` boots logged that morning (*UTC morning = 2026-11-04 evening PST; the
  "daily-driver" was Plan 01's T6 test boot 3 — host agent session, 2026-11-04*), none `--single`. They corroborate Plan 01's
  boot 3; they are not a substitute for T6's directed boots, and `--single`'s geometry is still unknown.
- *Superseded in part, 2026-12-19 (Plan 35):* "not possible" was true of Flash-Next's expert cache at that size. Smaller packs share
  the card: `./run-two` serves Muse and Qwen4 together, each with `--kv-pool full` (§ *Two servers on one card…*). A mode comparison of
  one model is still sequential.

## This host: one sm_120 card, 125 GiB RAM [LIVE 2026-11-04]

- `nvidia-smi`: GPU 0 RTX PRO 6000 Blackwell Workstation, 97,887 MiB, cc 12.0; GPU 1 RTX 4060,
  8,188 MiB, cc 8.9 (not usable by Basalt). `free -g`: 125 GiB total.
- docker 29.8.1, shellcheck 0.11.0, python3 3.14.10; no `gh`, no `hadolint`.
- **Tool versions here are the 2026-11-04 shell's view, not a host constant** (checked 2026-11-05 from
  the agent container, which reports docker client 29.9.2, `python3 3.12.16` (`python3 -VV`; pyenv,
  `~/.pyenv/versions/3.12.16`; the box's `/usr/bin/python3` is 3.15.0) and keeps `shellcheck` at
  `~/.local/bin`, and has no `ss`). Re-check in the shell that will use the answer — see
  `context/pitfalls.md` § *Empty output from a failed command was recorded as a measurement*.

---

## Basalt's history cannot be diffed against the project it forked from — the two repos share 0 commit SHAs and have no merge-base [LIVE 2026-11-05]

`jesdga95/basalt` declares itself (in the pinned tree's `AGENTS.md:3`, `CONTRIBUTING.md:56`,
`README.md:68`) a fork of `Niko1221/Strata`, and GitHub reports `fork=false` — which means **no
fork-network link**, not that the relationship is false. Measured at `dc047a77` against a pristine
`git fetch --filter=tree:0 --no-tags origin main` of Strata: **5,637 commits** on
`refs/remotes/origin/main` (`ffa80d73…`). Pristine-check first: `count-objects` went `in-pack 0` → 5,637
after the fetch, and there is no `objects/info/alternates`. Result: **0 shared commit SHAs, different
root commits, no merge-base.** They are two rewritten variants of one history — **844** commit pairs match
on the content key `(tree, author-date, committer-date, subject)`, with **0 duplicate keys on either side**
(2,194 distinct keys across our 2,194 commits; 5,637 across their 5,637).

Our 2,194 commits split at **2026-10-05T00:00:00Z** (the Software Heritage visit date, one day before
`jesdga95/basalt` was created): **861 before, 1,333 after**. **844 of the 861 (98.0 %) have a content twin
in Strata's `main`; 0 of the 1,333 after do.** That is the fork boundary measured by content, not by a
merge-base. The **17 unmatched pre-fork commits** are all authored 2026-09-27 … 2026-10-04 — 16 by
`Jesus Gulfo` (the `STRATA_*` opt-in kernel/serve work) and one Niko1221 housekeeping commit — i.e. work
in our line on the eve of the fork that Strata's *current* `main` does not carry; whether upstream dropped
it or rewrote it out is **not established**. None of them is a `src/platform/` seam commit. Two
consequences: the carried-over line is bounded at **≤ 2026-10-04**, and 17 pre-fork commits join the
"no external existence" set that § 6's read order rests on.

> ⚠ **A date partition is undefined until its basis is named.** This entry published **882 / 1,312** for
> months-equivalent of the same history, because the script compared `--date=iso-strict` output as a
> *string*, which partitions by the **author's local calendar date**; on a **UTC instant** it is
> **861 / 1,333**. Both are internally consistent; the UTC basis is the one quoted from here on
> (`98.0 %`, 17 unmatched). `pitfalls.md` item 16.

Canonical figures for this entry: `audit/wave0/t2-lineage.txt` §§ 0–4 (raw output and controls).
Command-level traps: `pitfalls.md` § *Cross-repo git forensics*.

- **The strongest form of the measurement** (`t2-lineage.txt` § 11b): fetch **both** projects into **one**
  scratch store with the same command, then `comm -12 <(git rev-list A|sort) <(git rev-list B|sort)` →
  **`|A|=2194  |B|=5637  |A∩B|=0`**, with the store self-certifying (`in-pack` 7834 = 2194 + 5637 + 3 tag
  objects) and every count re-run under `GIT_NO_LAZY_FETCH=1`. It also cross-checks the `A..B` arithmetic
  both directions (`strata..pin` = 2194 = `|pin|`, `pin..strata` = 5637 = `|strata|`) against independently
  counted totals, and gives `v0.2.1..pin = 3` as a third *mechanism* (second *source*) for the engine fact.
  Note `git merge-base` between unrelated histories is **silent** (rc=1, no output), and
  `merge-base --independent` is **not** an unrelatedness test — see `pitfalls.md` § *Cross-repo git
  forensics*.

- **Consequence for any future work here:** `git log <strata>/main..<pin>`, `git cherry`, cross-repo
  `bisect` and blame continuity **run and print a confident wrong answer** (with no merge-base, `A..B`
  is just `B`). `git diff A B` is the exception and stays sound — it is tree-to-tree. Join these
  histories by **content key**, files by **blob SHA**, changes by **`git patch-id --stable`**.
  **Never compare *commit* SHAs between the two repositories** — they share none, which is what makes the
  tools above necessary rather than merely tidier. The ban covers commit identity only: the blob-SHA and
  patch-id joins named one clause earlier are the intended method, and `plans/abandoned/02_basalt_vendor_audit.md`
  § **T2b** (U12) requires them.
- **Version names collide.** Basalt publishes 3 tags, Strata 95 (to `v0.2.10`); `v0.1.0` and `v0.2.1`
  exist on both sides pointing at **different commits**. An unqualified `v0.2.1` is ambiguous —
  in this project's files it means **basalt's** (`1b3f6964`, tree `515676c1`).
- The fork's own metadata is intact: 0 files under `src/`, `include/` or `cmake/` mention Strata, so
  lineage is invisible in the build and visible only in git.

## In this history, 71 % of pre-fork commits and 97 % of basalt-era commits self-declare AI co-authorship — disclosure, not authorship [LIVE 2026-11-05]

**Read the qualifier before the numbers.** Basalt's own `AGENTS.md` **instructs** contributors to end each
commit message with the co-author line their tool specifies, so these trailers are a **house convention**
that records what the committer *claimed* about how the commit was made. A trailer is **disclosure, not
authorship**: the defensible sentence is *"this history self-identifies as substantially AI co-authored"*.
It is never a statement that AI wrote the code, and it is never a share of *code originality* — 97.9 % is a
share of lines in 80 files under one blame pass, and code originality has no denominator here.

Method: `git log -z --format='%H\t%B'` (NUL between records, tab inside them — the other form silently
returns zero, `pitfalls.md` item 12), matched case-insensitively against
`co-authored-by: (claude|openai|chatgpt|copilot)` / `claude-session:` / `generated-with:`. Every population
below names itself, because the four counters are similar in magnitude and are not interchangeable.

**The 80**: the 87 rows of `audit/wave0/t2-author-census.tsv` minus the 6 `BINARY_SKIPPED` Tier A assets and
the 1 vendored `stb_image.h` (`B-vendored@T5`) — 69 `A-planned` + 11 still `unassigned` in the manifest, so
the set is **census-derived, not tier-derived**, and its provenance is that file, not a tier name.

| Population (each row is a different denominator) | With an AI trailer | Share |
|---|---|---|
| Commits reachable from `dc047a77` (whole history) | 1,907 / 2,194 | 86.9 % |
| … **pre-2026-10-05 UTC** — the inherited pre-fork line | 615 / 861 | **71.4 %** |
| … **post-2026-10-05 UTC** — work in `jesdga95/basalt`'s own repo | 1,292 / 1,333 | **96.9 %** |
| Blamed lines in the **80 first-party census files** (9 % of the 219,247 audited lines) | 19,682 / 20,111 | 97.9 % |
| Distinct commits those blames credit | 329 / 367 | 89.6 % |
| `Niko1221/Strata refs/remotes/origin/main`, as fetched 2026-11-05 | **8 / 5,637** | 0.14 % |

- **The pre/post split is the point.** 86.9 % is a property of *inherited* history two-thirds of the way
  through; the share inside basalt's own repository is **96.9 %**, and the ancestor's own pre-rewrite line
  was already **71.4 %**. So this is not "basalt is 86 % AI-generated", and it is emphatically not "Strata
  was human-written".
- **The last row is a trap, not a contrast.** That line was rewritten (next entry), so post-edit it is not
  a disclosure record at all; the 8 remaining trailers were not individually characterised. Read it as
  *AI involvement established in our line, unresolved in theirs where the disclosure was removed.*
- **Capability rank is unaffected** — a metadata finding has no capability dot; it is recorded for
  **evidential weight**. **Canonical figures, owned by** `audit/wave0/t2-provenance.txt` § 10 (it prints
  every population above); heaviest files and the read-order consequences are owned by
  `audit/wave0/t2-boundary-authorship.txt` § 6.

## The ancestor project rewrote its published mainline; the only measured delta is AI-attribution metadata [LIVE 2026-11-05]

Across the 844 byte-identical-content commit pairs described above: Claude trailers **1,049 ours / 0
theirs**, human co-authors **22 / 22**, Codex trailers **3 / 3** — one tool's attribution removed, every
other trailer preserved. The two root commits are identical in tree (`4591e4ca…`), author, committer and
**both** epochs, differing only by our root's extra `Co-Authored-By: Claude Opus 5.5 (1M context)` and
`Claude-Session` lines. Corroboration: Software Heritage's 2026-10-05 visit records **Strata's own
`refs/tags/v0.1.0` at *our* trailer-bearing root**, where that tag points at the trailer-free twin today;
and `jesdga95/basalt` was created `2026-10-06T22:17:02Z`, i.e. **after** that record, so the
trailer-bearing line was the ancestor's published release before our fork's repository existed.

- **Motive is not established**, and preserving both epochs while editing only the message is
  `git filter-repo`'s *default* behaviour, which is a weaker claim than concealment. Four innocent
  explanations for basalt keeping the old line (compliance without erasure, a clean-room re-derivation with
  no motive at all, a third-party tooling accident, a custody transfer) are at
  `audit/wave0/t2-lineage.txt` § 5.
- **The method this forces on the audit: narrative history is editable; hash pins, trees, blobs and
  patch-ids are not.** Commit messages, author fields and tag targets are **not** evidence in this
  supply chain. Anchor every external claim to a named snapshot hash and a date, and check the object
  store before believing any prose — including a forge's metadata and this file's own summaries of it.
- **Not established:** who ran the rewrite, whether one party controlled the ancestor's origin URL at
  both dates, and therefore anything about *intent*.
  Canonical detail, each in `audit/wave0/t2-lineage.txt`: the four innocent explanations **§ 5**, the 2×2
  remote-presence matrix **§ 2**, the Software Heritage visit record **§ 7**, both-histories-in-one-store
  controls **§ 11b**.

## The pin's C++ engine is byte-identical to basalt's own `v0.2.1`; only `serve/` and docs moved [LIVE 2026-11-05][REPO]

`versions.env` asserts *"the engine is identical to v0.2.1"*. Measured at `dc047a77`: **3** commits and
**9** changed files since basalt's `v0.2.1` (`README.md`, three under `docs/`, five under `serve/`), **0**
under `src/` / `include/` / `cmake/` / `tools/` / `CMakeLists.txt`; over those engine paths
`|v0.2.1|=553`, `|pin|=553`, `|intersection|=553`, symmetric difference **0**. So Plan 01's Key Facts row
for this pin — written from GitHub's `compare/v0.2.1...main` on 2026-11-04 — is re-confirmed by local blob
identity, a stronger mechanism over the same source. **Three mechanisms, two sources**: GitHub's compare API
and a local `rev-list` at a tag fetched from GitHub both rest on *what `jesdga95/basalt` publishes today*, so
they would agree wrongly if the tag moved; the only corroboration from a different pair of objects is
`multimodel..main = 3` with merge-base at the `v0.2.1` peel target, measured in a different clone
(`audit/wave0/t2-lineage.txt` §§ 11, 11b). Practical effect: Plan 01's characterisation of the C++ engine
carries to this pin, so Plan 02's `src/platform/` reads start from partly-characterised ground; the stalest
point is `CMakeLists.txt` (287 commits, `unassigned` in the manifest).

## Hy4-flash on this card: every expert in VRAM, 106 s load from NFS; prompts need local NVMe [LIVE 2026-11-20][SOURCE]

- *2026-12-23:* `./run-hy4-flash` and its pack are gone (Plan 38); what follows is the record of the 2026-11-20 boot.
- From v0.5.0 (`ad274aa`) Basalt builds four models and this project serves two: Flash-Next (`./run`)
  and Hy4-flash (`./run-hy4`, Plan 11). **Supersedes the heading "Basalt loads only
  Qwen3.8-Flash-Next" above for the built pin**; that entry stands for `dc047a77`.
- Engine flags are per model (`src/program/cli/arguments.cpp:125-133`). Hy4-flash takes `--kv fp16|fp8`
  and no `--ple-io` (`src/models/hy4flash/adapter.cpp:56-75`); its context is 1024..1048576. The check
  that tells, with no load: `basalt --model <pack> <words> --gpu-plan` (gate step 5b).
- A pack names its model in `meta`: `"general.architecture":"hy4flash"` / `"qwen4exp"` (`pack_arch` in
  `lib/common.sh`; read 2026-11-20 from both packs).
- Live, `./run-hy4` defaults (`--max-context 362144 --kv fp16`, 1 slot), pack on NFS, 2026-11-20:
  `loaded   86.2GiB 105.8s`; `VRAM expert tier 77.84 GiB, 512 of 512 experts per layer (100%)`, RAM
  tier 0; dense 7.09 GiB, drafter 0.87 GiB; `6395 MiB of VRAM free with everything loaded`; 95 GiB of
  host RAM still available. A reload after an engine stop took 33.8 s.
- Prompt reading from NFS: 53 tok/s, bound by Engram reads (64 per token, 4 KiB direct, no RAM mode);
  a 14,150-token prompt tripped the 60 s watchdog. Not measured from local NVMe yet. Decode: one
  30-token reply at 24.3 tok/s — too short to quote as a speed.
- Why NFS was slow `[MEASURED 2026-11-20]` (`fio`, 4 KiB direct random reads of the `engram` section):
  1053 IOPS at QD 256 and 12.4 ms a read at QD 1 on first touch; 163934 IOPS and 0.05 ms once noir
  held the pages. The link is not the limit; uncached pages are seeks on noir's spinning array, and
  `O_DIRECT` keeps cosmo's own page cache out of it.
- Means: Hy4-flash fits this card whole; for real prompts the pack must be local, or its `engram`
  section must be in noir's page cache.
  Src: `context/plans/abandoned/11_hy4flash_launcher_tracker.md` Evidence.

## Inkling 2 Mini packs: v0.6.0 decodes NVFP4 and MXFP8 experts only; the MX8 pack serves, the 0.5.5 pack needs an older image [SOURCE][LIVE 2026-11-28]

- `[SOURCE]` At `111b050` (v0.6.0) the decode path's one caller of the routed experts
  (`src/models/inkling2/session.cpp:1631`) goes through `check_call`
  (`src/models/inkling2/kernels/experts.cu:170-175`): a layer's `gu_type` must be 40 (NVFP4) or 46
  (MXFP8), with `d_type` and `up_type` equal to it (`kNvfp4 = 40, kMxfp8 = 46` in
  `src/kernels/cuda/expert_tile.cuh:36`). Anything else throws `inkling2 experts_gate_up: the experts'
  formats or shape` per request, after a clean load.
- A pack states its experts' formats in its `experts.layout` section, text, one line a layer:
  `layer gu_type d_type offset blob_bytes` (`pack_expert_types` in `lib/common.sh` prints the distinct
  numbers).
- The two packs, both in `/mnt/noir/scratch/ai/llm/models/vllm/jesdga/`, read 2026-11-28:
  - `Inkling-2-Mini-NVFP4-MX8.basalt` — 19,606,374,189 bytes, sha256
    `28ec70723feaa037942a02f55b9d5e898276f3e62a3b1fa083745f932a041b99` (the model card's; hashed on
    noir by the owner and through the mount by the agent). Layers 0–19 `40 40`, 20–23 `46 46`.
    `./run-ink`'s default. The card says Basalt "0.5.6+" `[DOC]`.
  - `Inkling-2-Mini-NVFP4-q8.basalt` — 19,734,300,551 bytes, sha256 `f7b4e5f8…3787`. Layers 0–19
    `40 40`, 20–23 `8 8` (Q8_0). **No longer published**: the repository lists the MX8 file only.
- Which engine serves which `[LIVE]`: the q8 pack on v0.5.5 (870 requests, Plan 14 T4) and v0.5.7
  (248 requests, Plan 15 T2); **not** on v0.6.0 (2026-11-28 13:07 PST, every request `end=error`). The
  MX8 pack on v0.6.0: the owner's `./run-ink`, 2026-11-28 15:21 PST, `loaded   17.0GiB 4.5s
  cuda0=16.0GiB ram=1.0GiB` (the pack already in cosmo's page cache), `KV pool: 67980 MiB, 362144
  positions across the 1 slot`, `69780 MiB of VRAM free with everything loaded`; the first seven
  requests all `end=stop`, prompts up to 25,028 tokens, replies of 136 to 1,584 tokens at 293 to 358
  tok/s. Seven short replies in a minute and a half: a boot that works, not a speed. The MX8 pack on
  an image before v0.6.0 is not tested here.
- `[SOURCE 2026-12-02]` From v0.6.1 the caller no longer sends every layer to those kernels: at
  `9085245` (v0.6.2) `src/models/inkling2/session.cpp:1726-1748` takes them only when `gu_type` is 40
  or 46 with `d_type` equal, and otherwise runs `bk::native_quantize_q8_1` and
  `bk::native_expert_grouped` — "Q8_0 / other native expert formats (e.g. DQ8 packs' layers 20-23)"
  (#917). `check_call` itself is unchanged (`kernels/experts.cu:210-214`). So the rule in this
  entry's heading is v0.6.0's alone. **Read, not run**: no engine after v0.6.0 has been booted on the
  q8 pack here (Plan 19).
- Means: with no `IMAGE_OVERRIDE` `./run-ink` refuses the q8 pack; to serve it,
  `IMAGE_OVERRIDE=iphands/basalt-blackwell:cu1343-sm120-400b411 ./run-ink <the q8 pack>`.
  Src: `context/plans/16_basalt_repin_v060_tracker.md` Evidence;
  `context/plans/completed/18_inkling_mx8_pack_tracker.md` Evidence.

## Basalt's server decides what is a tool call, by the text around it: a `<tool_call>` inside a code fence or inline code is sent as text [SOURCE][LIVE 2026-12-04]

- `[SOURCE]` At `fb5945a`, `serve/frontend.py` `OutputParser` (the Qwen dialect, `serve/models/qwen.py`) parses
  the model's output into reasoning, content and calls. A call is `<tool_call>` followed by `<function=NAME>`;
  an opener inside a fenced block, an indented block or an inline code span is a quoted example and goes out
  as content (`OutputParser.feed`, content state; `CodeTracker._in_code`). The client never sees the
  difference except as a `text` part where a tool call should be.
- `[SOURCE]` `CodeTracker._track` pairs fence lines by CommonMark: a closing line is a run of at least the
  opening length with nothing but whitespace after it. A fence still open at `</think>` is kept for the
  answer (`_reset_track(keep_fence=True)`, upstream `81f52ae1c`). No server flag changes either.
- `[SOURCE]` Inside thinking, a call is taken only at the start of a line, outside code, with
  `<function=` after it (`call_in_reasoning`); anything else is reasoning text.
- `[LIVE 2026-12-04]` Qwen4-35B-A3B quoted a fenced block of its agent prompt in its thinking and closed
  the quotation on the fence line (`` ```" ``). All six calls of that answer reached Opencode as text.
  Plan 23 carries `patches/0002-held-fence-calls.patch`: a fence carried over `</think>` and not yet closed
  by the answer does not make the answer's calls text. In `patches/` since 2026-12-04 and in the image
  built that day (id `1afdf20fb307`, label `… 0002-held-fence-calls.patch:9b8185403b41`; its venv runs
  upstream's four fence and call test modules `OK` and the probe of gate step 2c gives the call). An
  older image leaks: check the `ai.basalt.patches` label of the one that is running.
- `[LIVE 2026-12-04]` The parser runs without an engine: `python3` with `jinja2`, from the root of a
  checkout, `from serve.frontend import OutputParser`; `feed(text)` then `finish()` return the events.
  The host's `python3` 3.14.10 lacks `regex`, `numpy` and `psutil`, so test modules that need
  `regex` do not load there; the image's venv has them and ships `serve/tests`.

## A 4 MiB stand-in pack is enough to check a launcher's flags against the engine [LIVE 2026-12-23][SOURCE]

- `basalt --model <pack> <flags> --gpu-plan` parses a model's flags before it looks for a card or a weight, so a pack with only a header
  and `meta` gets the real pack's verdict: good flags end at `gpu 0: CUDA sees 0 of the 1 GPUs chosen`, bad ones at the engine's own refusal.
- What the file needs at `14a54d7` (`include/basalt/core/model_format.hpp`, `src/core/model_file.cpp`): 64 KiB or more, every section at a
  multiple of 2 MiB, `file_bytes` right, and `general.architecture` in `meta`. DeepSeek also needs `deepseek41.context_length`, or any
  `--max-context` above 8192 is refused.
- `scripts/stand-in-packs` writes them for the gate when a kept launcher's default pack is not on disk (Plan 38). It proves flags only: no
  load, no expert format.
  Src: `context/plans/completed/38_remove_run_hy4_flash_tracker.md` Evidence.

## The launchers carry the models' full names from Plan 34; earlier records use the old ones [REPO 2026-12-19]

- Renamed on 2026-12-19 (Plan 34 T1, `ef18e44`), behaviour unchanged (each launcher's dry-run docker command byte for byte the same):

  | Old name (plans 01–33, `distilled.md`, `pitfalls.md`, `audit/`) | Name from Plan 34 | Model |
  |---|---|---|
  | `./run` | `./run-qwen3.8-flash-next` | Qwen3.8-Flash-Next (`qwen4exp`) |
  | `./run-qwen4` | `./run-qwen4-35b-a3b` | Qwen4-35B-A3B (`qwen4exp`), a preset that execs the one above |
  | `./run-hy4` | `./run-hy4-flash`, removed at Plan 38 (2026-12-23) | Hy4-flash (`hy4flash`) |
  | `./run-ink` | `./run-inkling2-mini` | Inkling 2 Mini (`inkling2`) |
  | `./run-deepseek` | `./run-deepseek-v4.1-flash` | DeepSeek-V4.1-Flash (`deepseek41`) |
  | `./run-m5` | `./run-mistral5-nano` | Mistral 5 Nano Preview (`mistral5`) |
  | `./run-muse` | `./run-muse-glimmer1.5-30b` | Muse Glimmer 1.5 30B (`museglimmer`) |

- Dated records keep the old names (history is append-only); read an old name through this table. Gate step-4 FAIL labels
  (`dry:m5`, `dry:muse`, …) stayed short: they are labels, not file names.

## Mistral 5 Nano on this card: all 512 experts a layer on the card at 1,048,576 × 6, fp8, and their RAM homes kept too [LIVE 2026-12-18][SOURCE]

- `./run-m5` (now `./run-mistral5-nano`) defaults on v0.9.0 (Plan 32 T3, engine log `storage/cache/basalt/1d60ae4189ee0485/engine.log`):
  `weights: 4.28 GiB on the card, experts (MXFP4) 46.22 GiB on the cards (512 of 512 a layer), 46.31 GiB in RAM, embedding 1.50 GiB
  in RAM; context 1048576, fp8 KV, MTP drafts 3`; `6 slots: KV pool 7771 MiB`; image encoder 3.11 GiB page-locked; `loaded 52.0GiB
  32.7s` in file order. Card 57,035 MiB used, host 60 GiB available.
- Every expert keeps a page-locked RAM home even when the card holds them all (`expert homes of 512 per layer: … RAM 512`): the shared
  `core::ExpertTier` (`src/models/mistral5/model.cpp`, `open_tier`). Decode never reads them (`hit=100.0% pcie=0.0%` on every request).
- Rates: alone 274–331 tok/s; over four hours of agent use (172 requests) a median of 228.2 tok/s for replies of ≥200 tokens, drafts
  accepted median 51 %; the same launcher on `0a44663` 323.3 tok/s over another day's mix (Plan 31 T2). Not a benchmark.

## Basalt's sampling: a request's value, then a server flag, then the pack's `general.sampling.*`, then the engine's own (`top-k` 20, `top-p` 0.95) [DOC][SOURCE][LIVE 2026-12-18]

- The pack's `general.sampling.temp`, `top_p`, `top_k`, `min_p`, `penalty_repeat`, `penalty_last_n` "are the defaults of the matching
  fields" (`vendor/basalt/docs/configuration/sampling.md` § *The model file's defaults*, at `ae6bfba`); the engine's `top-k` default is
  20 (`data/flags.toml:142`). A key the pack leaves out falls to the engine: Mistral's pack names no `top_k`, so without a flag it
  would sample at 20 where Mistral's card means off. Hence the launchers pass the whole preset (`./run-mistral5-nano`: `--top-k 0`).
- The start line prints the effective values (`temp=1.0 top_p=1.0 min_p=0.005`; Muse's pack: `top_p=0.95 top_k=64`).

## A tool call logs as `end=stop`: the `done` line prints the engine's finish, and the API names it `tool_calls` after [SOURCE][LIVE 2026-12-18]

- `serve/service_core.py:146` writes `end=` from the engine's finish; `serve/api/openai.py:150` turns a whole call's `stop` into
  `finish_reason: "tool_calls"` for the client (at `ae6bfba`). So the server log cannot count tool calls.
- Read them from the request monitor: `GET /api/monitor` lists the kept requests (up to 100) without `tools` and `tool_calls`;
  `GET /api/monitor?id=<id>` gives each one's `tools` offered and `tool_calls` parsed, and `output` holds any call left as text.
  Plan 32 T3: 98 calls in 100 requests; Plan 33 T3: 64 in 68; 0 left as text in either.

## One long prompt read slows every other slot's decode; a slot's printed rate is its mean since its first token [LIVE 2026-12-18]

- Mistral 5 at six slots (Plan 32, answered from `docker logs -t basalt`): while one slot read a 247,261-token prompt (31.5 s) another
  decoded at 60–90 tok/s, against 283–299 alone. v0.9.0 gives other slots turns between prompt chunks (before, they waited for the whole
  read); the prompt-scheduling flags (`--no-prompt-split` and the like) are Qwen4-only (`data/flags.toml`), so there is no Mistral knob.
- The `live` and `done` rates average from a reply's first token: a reply that started in a slow stretch keeps a low number after it
  speeds up (one ended at 131 tok/s having run about 300 alone at the end).

## Muse Glimmer 1.5 on this card: 16.3 GiB of weights with the drafter; its `KV pool` start line is a ceiling, not VRAM taken [LIVE 2026-12-19]

- `./run-muse` (now `./run-muse-glimmer1.5-30b`) defaults on `ae6bfba` (Plan 33 T3, `storage/cache/basalt/fce2ba4b3a6d801c/engine.log`):
  `weights: 16.33 GiB of NVFP4 on the card` (the DFlash 2 drafter's 1.74 GiB included), `image encoder: 1.62 GiB staged in page-locked
  RAM`, `VRAM reserve: 1024 MiB`, `loaded 16.3GiB 4.3s` from cache; `77942 MiB of VRAM free with everything loaded`.
- `KV pool: 74.94 GiB … 11377436 positions in all (6.9 KiB each)` at the default `--kv-pool on`, while `nvidia-smi` showed 19,872 MiB in
  use: the line states what the pool may grow to; cells are taken as slots fill them. With `--kv-pool full` the start adds
  `--kv-pool full: 16.62 GiB of KV held from start, never trimmed` (400,000 × 6, Plan 35 T2).
- First 67 requests of an agent session: all `end=stop`, 64 tool calls parsed, decode median 318.5 tok/s (replies ≥200 tokens), drafts
  accepted median 30 %; short tool turns 540–918 tok/s. Upstream's 5090 conversation figure is 292 tok/s.

## `/health` answers 200 while the weights still load; a server is ready at `"loaded": true` [SOURCE][LIVE 2026-12-19]

- `serve/handler.py:497` (at `ae6bfba`): 503 only before the service registers; from then on 200 with `"loading"`, `"loaded"` and a load
  `percent`, unless the server runs with `--health-loading 503` (line 508). The owner's first `./run-two` took Muse's 200 at 4 s, during
  `planning weight allocation`, and started Qwen4 before Muse had taken its VRAM. `./run-two` waits for `"loaded": true`.

## Two servers on one card: `--kv-pool full` on both fixes each one's VRAM; Muse and Qwen4 at 400,000 × 6 take 83.7 of 95.6 GiB [LIVE 2026-12-19][DOC]

- By default each engine grows its KV into free VRAM (`--kv-pool on`; Qwen4's elastic ceiling follows "other allocations",
  `vendor/basalt/docs/running.md` § KV pool). `--kv-pool full` holds `--max-running` × `--max-context` from start, "the process's
  VRAM stays flat" (same doc).
- `./run-two` (Plan 35 T2): Muse first, `--kv-pool full: 16.62 GiB of KV held from start`; then Qwen4, `expert cache auto: 56.13 GiB
  free … -> 10240 slots`, `the KV floor's 27902 MiB fit the room beside the expert cache: the placement is as without it`, `27.25 GiB of
  KV held from start`, `11612 MiB of VRAM free with everything loaded`. `nvidia-smi` 85,696 MiB of 97,887; 31 MiB of movement while both
  decoded at once (Muse 134 tok/s, Qwen4 243 tok/s on one prose reply each).
- Start order: Muse refuses a floor that does not fit; Qwen4 places its expert cache in what is left and gives its last expert slots
  to a floor that does not fit beside it. So the rigid one goes first.
- `refuse_busy` (`lib/common.sh`) checks only the port and names it is given: a launcher with another `PORT` and `NAME` starts beside a
  running server without noticing. `./run-two` checks both ports and all its names before either start.

## Basalt v0.9.0 to v0.10.0 here: what each of the three repins needed [REPO][SOURCE][LIVE 2026-12-19]

- **v0.9.0 (`e013a79`, Plan 31 T1)**: `patches/0001` and `0003` each broke on one line under `--fuzz=0`: upstream's `src/platform/file.cpp`
  now includes `<cstdlib>` itself, and `tests/core/loader_test.cpp` calls a new `preallocated_staging(f)` before `cards_first(f)`. Re-fitted on
  a `git archive` export and regenerated with `diff -u`. The start line says `verify-window=` where it said `spec=`. 418 commits, no flag removed.
- **`main` at `0a44663` (T4)**: v0.9.0 and 45 commits, mostly Mistral 5; nothing of ours moved. An untagged commit's `basalt --version`
  prints the last tag's version (`v0.9.0`).
- **`main` at `ae6bfba` (T5)**: the v0.10.0 tag (`a4cfc94f`) and two commits. No flag removed, `--conversation-cache-park-mode` added (153
  engine flags, 89 serve modules); `pyproject.toml` and `uv.lock` cap Python below 3.15 (the image's venv is 3.12.3); `museglimmer` joins
  the built-in models, so `-DBASALT_MODELS=all` builds it (one more nvcc remark). `patches/0001` applies at line offsets 1 and 34 in
  `file.cpp`: `--fuzz=0` refuses fuzz, not offsets, so the preflight passes and the patch, and its label, stay unchanged.
- `/v1/models` names a model's top effort tier as the template does (`xhigh`, `high`) where 0.9.0 said `max`; a request or
  `--reasoning-effort max` still runs at the top tier (`docs/changelog/0.10.0.md` § *Upgrading*).

## Open Questions

- ~~Does an NVFP4 Flash-Next pack fit entirely in 96 GiB VRAM, or which share lands in RAM, and
  what `ulimit -l` / `--ulimit memlock` does the container need for the RAM tier to page-lock?~~
  RESOLVED (Plan 01 T6): every expert fits in VRAM (DQ6_K entry above), with a RAM copy beside it;
  `--ulimit memlock=-1` gives `unlimited` in the container and Basalt printed no fallback warning.
- Which of the image's upstream defaults (`expert-cache`, `prefill`, `kv`, `--spec` depth) are
  already right for this card? `bin/basalt-probe` "suggests values" (`docs/probe.md`) — owner run.

<!-- Things we believe but have not confirmed. Check here before trusting a related assumption;
     move an item up (with its tag) once it is confirmed, or into pitfalls.md if it bit. -->
