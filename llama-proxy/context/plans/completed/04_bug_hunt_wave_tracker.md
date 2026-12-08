# Plan 04 — Bug-hunt wave: panic guards, fix-layer fidelity, stats semantics — Tracker

## Overview

- Status: 100% complete (11/11 tasks)
- Start date: 2026-12-08
- Plan: `context/plans/completed/04_bug_hunt_wave.md`
- Evidence: this tracker's Evidence table; reproductions run from a scratch crate at `/tmp/opencode/lp-repro` (public fix API) and a live debug binary (`/tmp/opencode/lp-panic/config.yaml`, single backend, port 18799). Test environment: this box, debug profile, 2026-12-08.

## Resume Instructions

1. Read the project root `CLAUDE.md`, `context/plans/RULES.md` (in full), then `04_bug_hunt_wave.md`.
2. Environment: plain `cargo` (1.100.1); the `--features influxdb` gate legs CANNOT build here (openssl-sys vs OpenSSL 4 — SERIES standing constraint); run the runnable legs: `cargo check --workspace`, `cargo clippy --all-targets` (READ the output — exit 0 alone does not prove zero warnings; the two unused-dep manifest warnings are pre-existing and out of scope), `cargo fmt --check` (run `cargo fmt` first if edits reflow), `cargo test --workspace --lib`.
3. Ordering: T1→T11 in plan order. T7 before T8 (same file; T8's verdict rides T7's restructure). Each task: edit → pinning test → gate legs → tracker row → commit, all together (Rule B).
4. Commit per task as `[proxy][P4][T<n>][<topic>] <summary>`, with **this tracker's row in the same commit**; the scope tag must match RULES.md Rule B (`[proxy]`, never `[llama-proxy]`).
5. Git discipline: never push; no co-author trailers; history append-only; stage explicit paths only (`git add llama-proxy/...`) — the monorepo root carries OTHER projects' uncommitted work (server/basalt etc.) that must never be staged.

## Open Unknowns

- Whether any existing test pins the serde-normalized OUTPUT FORMAT of a dup-filePath repair (T7 would change it to verbatim bytes). Settle in T7 by running the suite and reading any failure; record the re-pin rationale in Notes.

## Progress

| # | Task | File / Module | Status | Notes |
|---|------|---------------|--------|-------|
| 1 | T1: non-object bodies verbatim (B1) | `src/proxy/handler.rs` | done | guard before the rewrite block; `null` root now verbatim too — Open Question 5 chose itself in implementation, pinned in `non_object_json_roots_on_completion_paths_forward_verbatim` |
| 2 | T2: dump bytes-actually-sent (B2) | `src/proxy/handler.rs` | done | arg added (never trimmed — the F1 seam-split contract keeps its shape); prefer-sent-bytes mirrors streaming.rs `spawn_dump` |
| 3 | T3: hop-by-hop request headers (B3) | `src/proxy/handler.rs` | done | `forwards_to_backend` now consults `is_hop_by_hop_header` + TRANSFER_ENCODING; predicate doc updated ("both directions"); `proxy_passthrough`'s inline loop (:1924) left per plan scope — follow-up row below |
| 4 | T4: SSE accumulator guards (B4) | `src/proxy/streaming.rs` | done | non-object chunks skipped (top guard) + acc normalization; 4 message writes + finish_reason guarded object-or-null; anthropic `message_start` refuses non-object/non-null `message`. B4 was source-verified only — now pinned by 4 unit tests at the exact IndexMut sites |
| 5 | T5: Anthropic total_tokens (B5) | `src/stats/collector.rs` + docs | done | `total_tokens = input+cache_read+cache_creation+output`; docs synced (config.yaml.default, README, CLAUDE.md). **Re-pin**: `anthropic_cache_fields_are_extracted` had pinned total=120 (input+output) on a cache shape — see Notes |
| 6 | T6: null-usage merge guard (B6) | `src/stats/collector.rs` | done | `.filter(|v| !v.is_null())` on the usage get, matching the `model`/`metrics` siblings; docstring bullet updated |
| 7 | T7: byte-preserving dup repair (B7) | `src/fixes/toolcall_bad_filepath_fix.rs` | done | `cut_later_duplicates` byte surgery (spans → delete `preceding-comma..value.end`), `first_wins_filepath` gone; one test re-pinned (see Notes) |
| 8 | T8: recursion-limit verdict (B8) | `src/fixes/toolcall_bad_filepath_fix.rs` | done | `is_recursion_limit` (message-prefix marker) + `is_malformed` deep arm; **After-note outcome = minimal (b)**: deep-no-dups → not malformed (noise gone); deep-with-dups → malformed but fail-safe (surgery gate still needs `from_str`) |
| 9 | T9: depth-1 slot enforcement (B9) | `src/fixes/toolcall_malformed_arguments_fix.rs` | done | `first_nested_slot` string-aware scan (skip-regions for `{}`+stray-quote+`:` so the malformed shape cannot desync depth) → `Err(Rebuild)` on depth≠1 or in-string slot, checked BEFORE `candidate_keys`; REPRO2 now forwards original bytes, top-level control still fills |
| 10 | T10: augment timeout bound (B10) | `src/config/loader.rs` + `src/config/validate.rs` | done | `validate_augment_timeout_secs` (pub(crate) wrapper over `reject_over`, exact field name `augment-backend timeout_secs`) called from the augment arm; consistency bound — panic consequence already REFUTED in the plan (tokio sleep clamps) |
| 11 | T11: KV scrape single-flight (B11) | `src/proxy/compat.rs` | done | per-backend `Arc<tokio::sync::Mutex<()>>` side map (`KV_SCRAPE_LOCKS`) taken BEFORE a cache re-check under it; `warm_kv_entry` factored (fast path + re-check share one shape); write-once comment fixed to the honest bound (one scrape per backend per backoff window, waiters share) |

**Status values**: `pending` | `in-progress` | `done` | `blocked` | `skipped` | `invalid` —
the last three always carry a reason in the row's Notes cell.

## Evidence

| Date | What ran (command / build / input) | Result | Runs | Spread / notes |
|------|------------------------------------|--------|------|----------------|
| 2026-12-08 | `cargo test --workspace --lib` (pre-wave baseline) | 960 passed, 0 failed | 1 | pre-existing state, not a wave measurement |
| 2026-12-08 | live: debug binary, single-backend :18799, `curl -d '[1,2,3]' /v1/chat/completions` | panic `cannot access key "stream" in JSON array` (index.rs:102), curl exit 52; `"hi"`/`42`/`true`/`/v1/messages`-array same; `null` root → 502 no panic; process survives, /health 200 | 1 per root type | B1 reproduction; process-survival observed, not measured |
| 2026-12-08 | T1: rebuilt debug binary (mtime checked vs log), same curls against the FIXED build | all roots → http 502 (verbatim forwarded, backend unreachable), `grep -c panicked` = 0 | 6 | pre-fix: panic + curl exit 52; post-fix: the proxy's own 502 error path. The debug attribution line needs RUST_LOG=debug to show (same level as its [C-L9] sibling) |
| 2026-12-08 | T1: `cargo test --workspace --lib` | 962 passed (960 baseline + 2 new pins) | 1 | fmt clean; clippy: only the 2 pre-existing unused-dep manifest warnings |
| 2026-12-08 | T2: live dump, mock backend :18700, client sends `"stream":true`, dump.enabled | backend received `"stream":false`; dumped `req.json` shows `"stream": false` (the sent bytes, not the client's true) | 1 | B2 fixed; pin `buffered_dump_records_the_bytes_actually_sent` |
| 2026-12-08 | T2: `cargo test --workspace --lib` | 963 passed (962 + 1 new pin) | 1 | fmt clean; clippy: only the 2 pre-existing unused-dep manifest warnings |
| 2026-12-08 | T3: `cargo test --workspace --lib` | 965 passed (963 + 2 new pins: raw-frame wire test + predicate pin) | 1 | fmt clean; clippy: only the 2 pre-existing unused-dep manifest warnings; plan's Verify for T3 is unit-level (no live leg) |
| 2026-12-08 | T4: `cargo test --workspace --lib` | 969 passed (965 + 4 new pins at the IndexMut sites) | 1 | fmt clean; clippy: only the 2 pre-existing unused-dep manifest warnings; plan's Verify for T4 is unit-level (B4 was source-verified, not live-proven, per plan) |
| 2026-12-08 | T5: `cargo test --workspace --lib collector::` | 66 passed; 1 RED first (`anthropic_cache_fields_are_extracted` pinned total=120) → re-pinned to 30620 → green | 2 | new pin `anthropic_total_tokens_spans_the_cached_prefix_and_reconciles_with_total_tps` (60_600, total_tps 20_000 reconciles); no-cache Anthropic (397) + `never_discounted` (pp numerator) unchanged |
| 2026-12-08 | T5: `cargo test --workspace --lib` | 970 passed (969 + 1 new pin) | 1 | fmt clean; clippy: only the 2 pre-existing unused-dep manifest warnings; docs synced same commit (Rule B6) |
| 2026-12-08 | T6: `cargo test --workspace --lib` | 971 passed (970 + 1 new pin) | 1 | fmt clean; clippy: only the 2 pre-existing unused-dep manifest warnings; internal stats-accuracy fix, collector docstring is the doc surface (README does not document merge internals) |
| 2026-12-08 | T7: scratch-crate REPRO1 via `create_default_registry().apply_fixes_with_context` | `size:123456789012345678901234567890` + `x:0.12345678901234567890123456789` byte-identical, first-wins `/a`, u64::MAX control intact (pre-fix: `1.2345678901234568e+29` / precision-lost) | 3 | B7 fixed at the registry layer, not just the direct `fix_arguments` call |
| 2026-12-08 | T7: `cargo test --workspace --lib` | 973 passed (971 + 2 new pins; 1 re-pin) | 1 | fmt clean; clippy: only the 2 pre-existing unused-dep manifest warnings; escaped-key scanner decode confirmed by `test_buffered_escaped_key_duplicate_first_wins` staying green |
| 2026-12-08 | T8: diagnostic — `top_level_key_count`/`top_level_key_spans`/`depth1_keys` on a depth-130 OBJECT with 2 filePaths | count=2, spans=2, keys=3 (all limit-free); `from_str` err = "recursion limit exceeded at line 1 column 135", is_syntax=true | 1 | validates the plan's "limit-free top_level_key_count" claim empirically before relying on it |
| 2026-12-08 | T8: scratch-crate REPRO3 (depth-130 array) | out unchanged (fail-safe): true — no regression | 1 | noise-removal pinned by unit test: `is_malformed` false → `applies` false → registry never attempts the fix |
| 2026-12-08 | T8: `cargo test --workspace --lib` | 976 passed (973 + 3 new pins) | 1 | fmt clean; clippy clean after renaming a camelCase test fn (snake_case lint) |
| 2026-12-08 | T9: scratch-crate REPRO2 + CTRL2 | REPRO2 out == in (nested slot refused, original bytes forwarded); CTRL2 top-level control still fills `file_path` | 1 | B9 fixed at the registry layer; pre-fix the old code injected `file_path` INTO the nested slot |
| 2026-12-08 | T9: `cargo test --workspace --lib toolcall_malformed_arguments` | 41 passed (37 + 4 new pins); `test_nested_empty_string_key_is_not_a_slot` + `test_braces_inside_string_value_are_not_slots` unchanged | 1 | full suite 980 passed; fmt clean; clippy: only the 2 pre-existing unused-dep manifest warnings; in-string regex claim verified by `in_string_slot_is_refused` |
| 2026-12-08 | T10: `check-config` CLI on a poisoned config (`timeout_secs: 18446744073709551615`) | exit 1: "augment-backend timeout_secs 18446744073709551615 exceeds the supported maximum 86400"; sane control (300) exit 0 | 1 | the plan's third Verify leg, run live; loader unit pin covers reject + cap/default/absent-load arms |
| 2026-12-08 | T10: `cargo test --workspace --lib config::` + full suite | 124 config tests, full 981 passed (980 + 1 pin) | 1 | fmt clean; clippy clean (only the 2 pre-existing unused-dep manifest warnings) |
| 2026-12-08 | T11: regression check — lock-hold temporarily removed, `kv_cache_info_concurrent_cold_callers_share_one_scrape` re-run | "4 concurrent cold callers -> 4 scrape(s), 0 spare frame(s) unconsumed", assertion FAILED — then restored, test green | 1 | proves the test catches B11 (fan-out is real: 4 callers = 4 scrapes without the lock) and the lock is what makes it 1 |
| 2026-12-08 | T11: `cargo test --workspace --lib compat::` + full suite | 10 compat tests (9 existing + 1 new), full 982 passed | 1 | sequential + Failed-backoff tests unchanged; fmt clean; clippy clean (only the 2 pre-existing unused-dep manifest warnings) |
| 2026-12-08 | FINAL: scratch-crate re-run (REPRO1/2/3 + CTRL1/2) against the post-T11 build | REPRO1 number bytes verbatim + first-wins `/a`; REPRO2 original forwarded; CTRL2 top-level fills; REPRO3 fail-safe unchanged | 1 | B7/B9/B8 fixed at the registry layer on the final build |
| 2026-12-08 | FINAL: live B1 re-run (debug binary :18799, backend :9 unreachable) | `[1,2,3]`/`"hi"`/`42`/`true`/null roots + `/v1/messages` array → HTTP 502 (proxy's own backend-error path), 0 panic lines in the log, process survives, /health 200 | 6 requests | B1 fixed live; the verbatim-forward attribution is a debug-level line (off by default) |
| 2026-12-08 | FINAL: live B2 re-run (config-dump.yaml, mock :18700, fake mode) | client `stream:true` → dumped `req.json` shows `"stream": false` | 1 | B2 fixed live: the dump records the bytes actually sent, not the client's |
| 2026-12-08 | FINAL: B10 CLI re-run | poison `timeout_secs: 18446744073709551615` → exit 1, "augment-backend timeout_secs ... exceeds the supported maximum 86400"; sane (300) → exit 0 | 1 | B10 fixed at the CLI on the final build |
| 2026-12-08 | FINAL: B3/B4/B5/B6/B11 re-run = full `cargo test --workspace --lib` on the final tree | 982 passed | 1 | these findings' reproductions are unit/mock tests inside the suite; the suite run IS the re-run |
| 2026-12-08 | FINAL gate: `cargo check --workspace` + `clippy --all-targets` + `fmt --check` + `test --workspace --lib` | all green (982 tests); clippy: only the 2 pre-existing unused-dep manifest warnings; the two `--features influxdb` legs remain unsatisfiable here (standing constraint, pitfalls.md Toolchain) | 1 | code state == the T11 commit; the close commit touches only `context/` markdown |

## Notes / Deviations

**Anything the plan asserted that turned out to be wrong, and what was done instead
(Rule E). Negative and inconclusive results too. Be blunt — a wrong Key Fact
recorded honestly is worth more than a clean-looking tracker.**

- **T5 — plan Key Fact wrong**: the plan's Key Fact table asserted "Anthropic tests do
  not pin `total_tokens` on the cache shape" (citing `collector.rs:1469`, `:2175`).
  FALSE: `anthropic_cache_fields_are_extracted` (:1703) pinned `total_tokens == 120`
  (input+output) on a cache-bearing shape (input 100 / cache_read 30000 /
  cache_creation 500 / output 20). T5 changes that number by design, so the test went
  RED on the first run. Re-pinned to `30620` (100+30000+500+20) with a comment naming
  the change; the no-cache Anthropic pins (397) and `never_discounted` (pp numerator)
  were untouched and stayed green. The plan's cited line numbers (:1469/:2175) were the
  no-cache and never_discounted tests — the cache-shape total pin was at :1720, which
  the Key Fact's read missed.

- **T7 — one test re-pinned (anticipated by the plan's Risk 1)**:
  `test_buffered_nested_duplicates_untouched_and_single_key_byte_identical` asserted
  that a NON-duplicate valid payload comes out as the serde round-trip
  (`serde_json::to_string(from_str(args))`) — i.e. NORMALIZED spacing/escaped keys.
  T7 removes the round-trip, so that path now returns VERBATIM. Re-pinned the
  assertion to `fixed == args` (byte-identical to input), which is what the test's
  own name ("single_key_byte_identical") always implied and what T7's contract
  demands. The two nested-dup arms of the same test (pass-through untouched) were
  unaffected. No production behavior depended on the normalization: the valid-JSON
  branch's no-dup arm is unreachable behind the `is_malformed` gate (a valid doc
  only reaches `fix_arguments` with filePath count > 1), so the re-pin touches a
  defensive path only.

- **T8 — After-note outcome recorded (the plan asked which)**: MINIMAL (b), as the
  plan's fallback. `is_malformed` now returns false for deep-but-valid args with no
  duplicate filePath (the B8 noise is gone: `applies` false → the registry never
  attempts the repair). A deep object WITH a duplicate filePath is still malformed
  (the fix's contract) but the repair FAIL-SAFES: T7's byte surgery lives in the
  valid-JSON branch, gated on `from_str::<Value>` succeeding, which the recursion
  limit blocks — so deep-with-dups routes to truncation, which cannot rebuild a deep
  doc, and the registry keeps the original. Making the surgery gate limit-free would
  be a restructure beyond B8's noise-only impact (the deep-and-dup intersection is
  vanishing, per the plan's Why-this-approach). Pinned by
  `deep_with_duplicate_file_path_is_malformed_and_fail_safes`.
  - **Plan claim validated**: the plan asserted `top_level_key_count` is "limit-free".
    Confirmed empirically before relying on it — on a depth-130 object it returns the
    true count (2), because serde's streaming `MapAccess`/`IgnoredAny` walk does not
    enforce the 128-depth Value-parser limit (diagnostic run, then removed).

- **T9 — the scan must SKIP each slot's own bytes, not just track depth**: the regex
  match is `[,\{]` + `{}` + stray `"` + `:` (+ `\s*`). Counting those bytes naively
  desyncs BOTH in_string (the stray `"` is not a delimiter) and depth (the `{}` token
  is not a container) on multi-slot documents — exactly the malformed shape this fix
  exists for. `first_nested_slot` builds the match's key-span regions up front and
  jumps each region's `[key.start, key.end + 2)` wholesale. Plan's "a `{}` inside a
  JSON string cannot match the regex per the escape invariant" is NOT quite true: a
  `,`/`{` delimiter inside a string value can start a match (e.g. `"x,{}":"/y"` inside
  a value); the scan refuses that case in-string, per the plan's own in_string arm.

- **T10 — B6 assessment: no README/config.yaml.default surface to update.** The
  bound changes an operator-visible outcome (a >86400 `timeout_secs` now fails
  `check-config` instead of loading and silently meaning "never times out"), but
  neither doc mentions `augment-backend.timeout_secs` at all (grep at commit
  time). The only sibling that appears in either doc is `chunk_delay_ms` (README
  synthesis example, :154) — and it states no cap either: NO bound is documented
  as a cap anywhere; their home is validate.rs's F12-R2 comment block + the
  loader pins. T10 follows that convention. The plan's Rejected Claims already
  refuted the panic consequence (tokio `sleep` clamps to far_future), so the
  helper doc and test comment say "consistency bound, not a crash fix" — the
  tracker does not upgrade that claim.

- **T11 — the re-check shape is `Option<Option<KvCacheInfo>>`** (`warm_kv_entry`):
  the OUTER `None` means "no usable entry — the caller may scrape" (absent, or a
  Failed whose window elapsed); `Some(None)` is a real cached answer (a clean
  stream with no gauge, or a Failed still inside its window — both answer "nothing
  to show" and must NOT re-scrape). Collapsing the two would re-introduce B11's
  sibling bug (re-scraping a known-absent backend per prompt). Lock ordering is
  acyclic: single-flight lock → cache lock, and the fast path's cache read guard
  is dropped BEFORE the single-flight lock is taken, so no path holds a cache lock
  while waiting on a scrape lock. The plan's comment fix (:231-238) landed with
  the lock: "exactly one writer per backend per lifetime" was the overstatement;
  the honest bound is one scrape per backend per backoff window, waiters sharing.

## Follow-ups

**Everything left below the bar becomes a row here, naming this plan or a later one.**

| Follow-up | Why | Lands in |
|-----------|-----|----------|
| `proxy_passthrough` (:1924) inline header loop still forwards hop-by-hop headers to monitoring backends (/props, /slots, /v1/health GETs) | Plan 04 T3 scoped the fix to `forwards_to_backend`; the passthrough loop has its own skip set (HOST/AUTHORIZATION only). Same RFC 9110 §7.6.1 obligation, lower impact (GET monitoring probes) | later plan or a P4 add-on row |
