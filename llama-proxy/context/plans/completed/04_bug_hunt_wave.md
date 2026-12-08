# Plan 04 — Bug-hunt wave: panic guards, fix-layer fidelity, stats semantics

> **Status**: done
> **Created**: 2026-12-08
> **Revised**: 2026-12-08 — closed at 11/11 tasks; T8's After-note outcome recorded as minimal (b)
> **Depends on**: N/A
> **Goal**: Fix the 11 bugs verified in the 2026-12-08 bug hunt — panic classes, fix-layer data corruption, stats semantics, dump fidelity, header hygiene, config bounds, scrape fan-out — one task per fix area, each with a pinning test.
> **Agent**: implementation agent

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Fix all 11 hunt-verified bugs, each in its own commit with a test that pins the fixed behavior.

**Deliverables**:
1. T1 — non-object JSON bodies on completion-shaped paths forward verbatim instead of panicking (`handler.rs`)
2. T2 — the buffered-path dump writes the bytes actually sent to the backend (`handler.rs`)
3. T3 — hop-by-hop request headers are not forwarded to backends (`handler.rs`)
4. T4 — the SSE accumulators skip/normalize malformed chunks instead of panicking (`streaming.rs`)
5. T5 — Anthropic-shape `total_tokens` counts the cached tokens (`collector.rs`)
6. T6 — a `usage: null` chunk cannot wipe the merged usage (`collector.rs`)
7. T7 — dup-`filePath` repair is byte-preserving: no lossy serde round-trip (`toolcall_bad_filepath_fix.rs`)
8. T8 — deep-but-valid arguments are not misclassified as malformed (`toolcall_bad_filepath_fix.rs`)
9. T9 — `{}`-slot filling refuses slots that do not sit at depth 1 (`toolcall_malformed_arguments_fix.rs`)
10. T10 — `augment-backend.timeout_secs` is bounded like its sibling fields (`loader.rs`)
11. T11 — the KV-cache scrape is single-flight per backend (`compat.rs`)

**Estimated effort**: Large (3 days) — each fix is small; the effort is per-task verification (Rule A) and the pinning tests.

---

## Scope

**In**: the 11 findings below; pinning tests for each; README/CLAUDE.md/config-defaults lines a fix makes stale (Rule B6); tracker evidence.
**Out**: the unused-dependency warnings (`anyhow`, `tempfile` — hygiene, not part of the 11); the `just gate` / `--features influxdb` standing constraints (SERIES.md — human call); Plan 03's open items; the malformed-fix deep-doc noise intersection (recorded as a T8 follow-up row).

---

## Context

Why this plan exists: the 2026-12-08 bug hunt (four parallel module reviews — routing/handler/config, streaming/synthesis/reprompt, stats/exporters, backends/fixes/augment — plus owner-directed verification) confirmed 11 defects. Every finding below was verified by reading the code and, where marked ▶, reproduced through the built binary or the public fix API from a scratch crate. Reproductions are pasted verbatim in `### Pre-Identified Bug/Issue`; the hunt's full reasoning is not restated here — the tracker's Evidence table carries the commands.

Threat model note: this proxy exists to sit between clients and local backends that emit **malformed** output (the fix layer is for exactly that). Two findings are client-triggerable (T1), the rest are backend-triggerable, config-triggerable, or operator-tooling fidelity.

### Pre-Identified Bug/Issue

**B1 (T1) — network-reachable panic on non-object request bodies.** `handler.rs:1416` `json["stream"] = Value::Bool(false)`; serde_json's string `IndexMut` panics on any non-object/non-null value (`serde_json-1.0.149/src/value/index.rs:96-104`: only `Null` is promoted). `prepare_request` (`handler.rs:1330`) accepts any valid JSON root. ▶ Live against the built debug binary (config: single backend, port 18799):

```bash
$ curl -s -X POST http://127.0.0.1:18799/v1/chat/completions -H 'Content-Type: application/json' -d '[1,2,3]'
thread 'tokio-runtime-worker' panicked at .../serde_json-1.0.149/src/value/index.rs:102:18:
cannot access key "stream" in JSON array
curl exit 52 (empty reply)          # also: "hi", 42, true roots; /v1/messages path
# null root: no panic (IndexMut promotes Null) -> 502 as expected; process survives, /health 200
```

**B2 (T2) — dump records the client's request, not the bytes sent.** `handler.rs:1668-1692` dumps `serde_json::to_vec(&request_json)`; the streaming path explicitly passes `backend_request_for_dump` — "The bytes actually sent" (`handler.rs:958`, `:1040-1042`) — but `handle_non_streaming_response` (`:1073-1083`) never receives it. Fake-mode dumps show `"stream": true` while the backend got `false`, and miss augmentation + model/temperature overrides.

**B3 (T3) — hop-by-hop request headers forwarded.** `forwards_to_backend` (`handler.rs:1354-1359`) skips only HOST/CONTENT_LENGTH/AUTHORIZATION/ACCEPT_ENCODING; `Connection`/`TE`/`Trailer`/`Upgrade` reach backends, while the response direction uses `is_hop_by_hop_header` (`:422-429`) — whose comment claims it is "the only definition" consulted in "the extracted copy helper", i.e. response sites only. RFC 9110 §7.6.1: proxies MUST NOT forward them.

**B4 (T4) — SSE accumulators panic on malformed chunks.** `streaming.rs` `merge_chunk`: :1459 (`envelope["choices"]` on a scalar/array first-chunk root), :1477/:1486/:1496/:1504 (`acc_msg["..."]` when a choice's `message` is a scalar), :1551 (`acc_choice["finish_reason"]` on a scalar choice); `merge_anthropic_events`: :1276/:1355/:1367 (`message_start` clones the backend's raw `message` unvalidated, then IndexMut-writes). Same proven IndexMut semantics as B1. Runs in the spawned `StreamObserver` (`:1112`) after bytes were forwarded → lost stats/dump + panic noise, not client corruption. Source-verified (not live-proven).

**B5 (T5) — Anthropic `total_tokens` excludes cached tokens.** `collector.rs:344` `total_tokens = input + output`, while :347-349 documents `input_tokens` as DISJOINT from `cache_read/cache_creation_input_tokens` (and :353-357 sums all three for `context_used`). OpenAI-shape `total_tokens` subsumes the cached prefix → same key, different quantity per shape; the `total_tps` doc (`collector.rs:53-58`, "spans every token the request moved ... reconciles with sum(total_tokens)") and pitfalls.md ("work= deliberately keeps cached tokens") are false on Anthropic cache traffic. Neither Anthropic test pins `total_tokens` on the cache-bearing shape (checked `collector.rs:1469`, `:2175`).

**B6 (T6) — `usage: null` wipes merged usage.** `collector.rs:811-813`: `chunk.get("usage")` treats JSON `null` as present and overwrites; the sibling fields in the same function explicitly guard null resends (`model` :814-818, `metrics` :822). A trailing null usage chunk after the real one loses all token counts (sample then skipped from export, visible only in `EXPORTS_SKIPPED_TOTAL`).

**B7 (T7) — dup-`filePath` repair corrupts big integers / high-precision decimals.** `toolcall_bad_filepath_fix.rs:142-149` round-trips through `serde_json::Value` without `arbitrary_precision`, contradicting its own contract (:139-141 "Non-duplicate fields keep this serde round-trip byte-for-byte"). ▶ Reproduced via `create_default_registry().apply_fixes_with_context` (scratch crate):

```
in : {"content":"c","size":123456789012345678901234567890,"filePath":"/a","filePath":"/b"}
out: {"content":"c","size":1.2345678901234568e+29,"filePath":"/a"}      ← size corrupted
in : {"content":"c","x":0.12345678901234567890123456789,"filePath":"/a","filePath":"/b"}
out: {"content":"c","x":0.12345678901234568,"filePath":"/a"}            ← precision lost
control (size=u64::MAX): survives exactly
```

**B8 (T8) — deep-but-valid arguments misclassified as malformed.** `toolcall_bad_filepath_fix.rs:116` gates on `serde_json::from_str` (recursion limit; ▶ "recursion limit exceeded at line 1 column 128" at depth 128-130, class `Syntax`), while the `json_scan` walker has no recursion limit. Valid deep arguments → `is_malformed` true → failed fix attempt + ERROR log noise. Fail-safe holds (▶ output unchanged), so impact is noise only.

**B9 (T9) — nested `{}` slots filled with top-level schema keys.** `toolcall_malformed_arguments_fix.rs:47` slot regex `[,\{](?P<key>\{\})":\s*` is not depth-aware while the bijection proves presence only at depth 1 (`candidate_keys` → `top_level_key_count`). ▶ Reproduced:

```
schema: write(file_path, content); top-level has content -> candidates=[file_path], slots=1
in : {"content":"c","meta":{"a":1,{}":"/y"}}
out: {"content":"c","meta":{"a":1,"file_path":"/y"}}   ← injected at NESTED depth;
                                                         top-level file_path still missing
control (top-level slot): {"content":"c",{}":"/y"} -> {"content":"c","file_path":"/y"} ✓
```

Registry logs "Successfully fixed" on the schema-violating output.

**B10 (T10) — `augment-backend.timeout_secs` unbounded.** `loader.rs:30-33` validates only url+model; the F12-R2 sweep (`validate.rs:116-129`) bounded every sibling instant-overflow field (`timeout_seconds`, `failure_cooldown_secs`, `max_total_ms`, `chunk_delay_ms`). **Panic consequence refuted**: reqwest's client timeout goes through `tokio::time::sleep`, which `checked_add`s and clamps to `Instant::far_future()` (`tokio-*/src/time/sleep.rs:123-131`) — no panic; a huge value silently means "never times out". Consistency gap only.

**B11 (T11) — KV scrape fan-out on cold cache.** `compat.rs:198-241`: read-check releases the lock, runs the ≤2s scrape, then writes — N concurrent cold requests each run the full scrape; the comment's "exactly one writer per backend per lifetime" (:237-238) overstates. Bounded duplicate work, not a leak.

### Why this approach

- **T1**: guard the root type and forward verbatim with a `[C-L9]`-style attribution debug, mirroring the existing unparseable-body arm (`handler.rs:1394-1405`). Rejected: answering 400 — the proxy does not reject bodies the backend should reject (transparency principle); rejecting only in fake mode would make the panic mode-dependent. Note the deliberate behavior change for `null` roots: today IndexMut promotes `null` → `{"stream": false}` (a silent rewrite); verbatim forwarding is the more transparent contract and matches the guard's rule ("a completion-shaped body the rewrites cannot own goes forward untouched").
- **T4**: skip non-object chunks and normalize non-object/non-null accumulators; guard each `message`/`choice` write site with `is_object() || is_null()` (null promotes safely). Rejected: fabricating structure for malformed chunks — stats would read fiction; the observer's contract is "measure what the backend sent", and a scalar chunk carries nothing.
- **T5**: make `total_tokens` mean "every token the request moved" on BOTH shapes (Anthropic: input + cache_read + cache_creation + output). This is what the `total_tps` doc and pitfalls.md already claim. Rejected: doc-only fix — leaves the cross-shape inconsistency a dashboard hits, and contradicts two existing written contracts. `prompt_tokens` stays wire-faithful per shape (it mirrors `input_tokens`/`prompt_tokens` as reported).
- **T7**: byte surgery on the raw document — delete later dup spans (`preceding-comma..value.end`) using `top_level_key_spans`, the pattern already demonstrated in `json_scan.rs` tests (`rebuild_first_wins`, json_scan.rs:484-505). No serde parse of the document at all → every surviving byte (including number tokens and formatting) is verbatim, fixing both corruption sites (non-winner fields AND the winner value, which `first_wins_filepath`'s parse also corrupts today). Rejected: `arbitrary_precision` crate-wide — dependency + behavior churn across the whole proxy for one fix; and "refuse when a number fails exact round-trip" — loses the repair on documents the fix exists for.
- **T8**: treat a recursion-limit parse failure as "valid as far as we can tell" → `is_malformed` false → no fix attempt, no noise. Deep-with-dups keeps today's client-visible outcome (original bytes; the repair attempt fails-safe today too) minus the ERROR log. Full byte-surgery repair for deep dups rejected as out of proportion: the intersection (depth >127 AND dup depth-1 filePath) is vanishing, and surgery would need a limit-free validity gate — follow-up row.
- **T9**: a string-aware depth scan of the raw arguments; any slot not at depth 1 → `Err(Rebuild)` (fail-safe keeps the original + operator signal), consistent with the module's mismatch handling (:104-124). Rejected: silent `Ok(None)` — nested slots ARE the malformed shape, just unrepairable by this fix; a refusal must be visible. Rejected: reusing `depth1_keys` on the masked copy — it proves which keys are top-level, not where the slots sat.
- **T10**: reuse the `reject_over` pattern with the exact field name (`augment-backend timeout_secs`, `MAX_TIMEOUT_SECONDS`).
- **T11**: per-backend single-flight — a side map of `Arc<tokio::sync::Mutex<()>>`, hold the lock across the scrape, re-check the cache after acquiring (a waiter finds the entry installed). Rejected: writing a `Failed` placeholder before scraping (degrades concurrent answers to no-labels); comment-only fix (the fan-out is real backend load, N× the scrape).

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| serde_json string IndexMut panics on non-object/non-null | `index.rs:96-104` (`panic!("cannot access key ...")`); only `Null` promotes | read serde_json-1.0.149 source; ▶ live curl (B1) |
| `rebuild_first_wins` cut pattern exists and is tested | `json_scan.rs:484-505` (test-local helper, spans-only) | read `json_scan.rs`; spans are `pub(crate)` (`:80`) |
| serde_json recursion limit error | msg starts "recursion limit exceeded", class `Syntax`, depth ≥128 fails | ▶ scratch crate `deep` bin, 2026-12-08 |
| tokio sleep clamps huge durations | `checked_add` → `Instant::far_future()` | read `tokio-*/src/time/sleep.rs:123-131` |
| Anthropic tests do not pin total_tokens on cache shape | `collector.rs:1469-1536`, `:2175-2197` assert prompt/cached/rates only | read both tests, 2026-12-08 |
| `merge_stream_stats` null guards exist for model+metrics, not usage | `collector.rs:811-824` | read; B6 |
| StreamObserver is spawned after forwarding | `streaming.rs:1112` `tokio::spawn(observer.run())` | read; B4 impact bound |
| 960 lib tests green pre-wave | `cargo test --workspace --lib` → 960 passed | run 2026-12-08 |
| Gate legs runnable on this box | check/clippy(default)/fmt/test-lib; the two `--features influxdb` legs are NOT (OpenSSL 4, SERIES standing constraint) | run 2026-12-08; `context/pitfalls.md` Toolchain |

### Rejected Claims

- **"augment timeout_secs can panic on overflow"** — REFUTED: `tokio::time::sleep` `checked_add`s to `far_future`; T10 is a consistency gap, not a crash fix. Evidence: sleep.rs source + B10.
- **"reprompt can re-enter through the handler"** — REFUTED during the hunt: `send_follow_up` POSTs straight to the backend (`reprompt.rs:381-408`); the loop is bounded by `max_retries` + a `checked_add` deadline (`:449-460`); fixes apply after the merge (`handler.rs:1613-1624`).
- **"fixes-module `function["arguments"]` writes can panic"** — REFUTED: both sites are behind `function.get("arguments")` gates that only succeed on objects (`toolcall_bad_filepath_fix.rs:281`, `toolcall_malformed_arguments_fix.rs:224`).
- **"the handler's re-serialization corrupts response envelopes"** — noted, NOT fixed here: envelope numbers in LLM traffic fit u64/f64; tool-call args are strings (untouched). Recorded as a hunt observation; if T7's direction ever generalizes, revisit crate-wide.

---

## Step-by-Step Tasks

One wave: T1→T11 in order (handler panic first — the only client-triggerable one; T7 before T8 — same file, T8's verdict rides T7's restructuring). Exit gate: all tasks done, gate legs green, repros re-run against the final build, plan closed per Rule C.

### T1: Forward non-object completion bodies verbatim instead of panicking

**File**: `src/proxy/handler.rs`

**What to do**: In `apply_backend_overrides_bytes` (:1393), after the `looks_like_completion_request` gate and before the rewrite block, guard the root type: `if !json.is_object() { debug-attributed verbatim forward; return (body.to_vec(), false); }`. The `[C-L9]` attribution wording mirrors the unparseable-body arm (:1398-1403). This also removes the silent `null`→`{"stream": false}` promotion (see Why).

**Verify**:
```bash
cargo test --workspace --lib handler::          # new pinning tests
# live: rebuild, run with single-backend config on :18799, then
curl -s -X POST http://127.0.0.1:18799/v1/chat/completions -d '[1,2,3]' -H 'Content-Type: application/json'
# → NO panic in the log; backend (unreachable in the test config) gets the verbatim body; proxy answers its own error path
```
Expected: the B1 curl no longer prints `panicked at ... index.rs:102`; a `"hi"`/`42`/`true` root and a `/v1/messages` array root behave the same; an OBJECT root still gets `stream:false` forced (existing tests green); a `null` root now forwards `null` verbatim (pin the change in a test).

**Commit**: `[proxy][P4][T1][handler] forward non-object completion bodies verbatim instead of panicking`

### T2: Dump the bytes actually sent on the buffered path

**File**: `src/proxy/handler.rs`

**What to do**: Thread `backend_request_for_dump` (computed at :958) into `handle_non_streaming_response` (:1073-1083 call site; signature ~:1450s) and use those bytes in the dump task (:1668-1692) in preference to re-serializing `request_json` — mirroring `streaming.rs` `spawn_dump`'s prefer-sent-bytes pattern (:778-786). Keep the re-serialize fallback for the None arm.

**Verify**:
```bash
cargo test --workspace --lib
# live: config with dump.enabled + dump.path, fake mode, client sends stream:true:
curl -s -X POST http://127.0.0.1:18799/v1/chat/completions -d '{"model":"m","messages":[],"stream":true}' -H 'Content-Type: application/json' >/dev/null
grep -l '"stream": *false' <dump-dir>/*/req.*    # the dumped request shows what the backend got
```
Expected: dumped `req.*` shows `"stream": false` (and any model override), not the client's `"stream": true`; before the fix the same dump shows `true`.

**Commit**: `[proxy][P4][T2][handler] dump the bytes actually sent on the buffered path`

### T3: Keep hop-by-hop headers out of backend requests

**File**: `src/proxy/handler.rs`

**What to do**: `forwards_to_backend` (:1354) also skips `is_hop_by_hop_header(name)` and `TRANSFER_ENCODING` (framing is hyper's, mirroring the response direction's drop at :441). Update the `is_hop_by_hop_header` doc comment (:418-421): it is now consulted in BOTH directions; the "only place" sentence must change.

**Verify**:
```bash
cargo test --workspace --lib handler::
```
Expected: unit test — a request carrying `Connection: keep-alive`, `TE: trailers`, `Transfer-Encoding: chunked` reaches a mock backend WITHOUT those headers; `X-Custom` and `Accept` still forwarded.

**Commit**: `[proxy][P4][T3][handler] keep hop-by-hop headers out of backend requests`

### T4: Make the SSE accumulators skip malformed chunks instead of panicking

**File**: `src/proxy/streaming.rs`

**What to do**:
- `merge_chunk` (:1442): a chunk that is not a JSON object is skipped (`return acc.unwrap_or_default()` shape — keep the accumulator); a non-object, non-null accumulator is normalized to `{}` before the `(Some, _)` arm; the four `acc_msg["..."]` sites (:1476-1506) require `message.is_object() || message.is_null()`; the `finish_reason` write (:1551) requires the same on `acc_choice`.
- `merge_anthropic_events` (:1258): the `message_start` clone (:1272-1273) only replaces `message` when the raw value is object-or-null; otherwise keep the current message + trace/warn attribution.
- Comments state the class (serde_json IndexMut panics on non-object/non-null; same as handler's stream rewrite) so the next accumulator author sees the rule.

**Verify**:
```bash
cargo test --workspace --lib streaming::
```
Expected: new pinning tests — scalar first chunk, scalar `message` + delta, scalar choice then object choice with `finish_reason`, Anthropic `message_start` with scalar `message` — all return without panic and keep sane accumulators; existing merge tests (tool-call accumulation, usage-only chunks) unchanged.

**Commit**: `[proxy][P4][T4][streaming] skip malformed SSE chunks instead of panicking in the accumulators`

### T5: Count Anthropic cached tokens in total_tokens

**File**: `src/stats/collector.rs` (+ stale doc lines per Rule B6)

**What to do**: Anthropic branch (:341-358): `total_tokens = input + cached + cache_creation + output` (saturating), comment stating the cross-shape contract ("every token the request moved" — OpenAI's `prompt_tokens` subsumes the cache, Anthropic's `input_tokens` does not). Sync: the `total_tps` doc (:53-58) stays true as written; `config.yaml.default`'s stats comment "(prompt+completion) per wall" and any README work=/total_tokens wording get the Anthropic-shape clause; CLAUDE.md's stats-flow bullet `total_tps = (prompt+completion)/wall` likewise.

**Verify**:
```bash
cargo test --workspace --lib collector::
```
Expected: new test — Anthropic usage {input 50_000, output 100, cache_read 10_000, cache_creation 500} → `total_tokens == 60_600`, `total_tps` reconciles (60_600/duration); existing Anthropic tests (no cache fields) unchanged at 397/300; `anthropic_cache_read_tokens_are_never_discounted_from_the_prompt` still green (pp numerator untouched).

**Commit**: `[proxy][P4][T5][stats] count Anthropic cached tokens in total_tokens`

### T6: Keep a null usage chunk from wiping the merged usage

**File**: `src/stats/collector.rs`

**What to do**: `merge_stream_stats` (:810-825): `.filter(|v| !v.is_null())` on the usage get, matching the `metrics` sibling (:822); extend the docstring bullet (:800) to say null is not "present".

**Verify**:
```bash
cargo test --workspace --lib collector::merge_stream
```
Expected: new test — merge a usage-bearing chunk, then `{"usage": null}` → usage survives; existing last-present-wins test unchanged.

**Commit**: `[proxy][P4][T6][stats] a null usage chunk no longer wipes the merged usage`

### T7: Byte-preserving dup-filePath repair

**File**: `src/fixes/toolcall_bad_filepath_fix.rs`

**What to do**: In `fix_arguments`' valid-JSON branch (:142-150): when `top_level_key_spans(args, "filePath")` yields >1 span, produce the result by DELETING each later span's `preceding-comma..value.end` from the RAW string (the demonstrated `rebuild_first_wins` pattern, json_scan.rs:484-505 — productionize it beside the scanner or inline it here), then gate on `is_valid_json`. No `serde_json::to_string` of the document on this path; the `first_wins_filepath` parse goes away with it (the winner survives as original bytes). Surgery precondition: each later span has a preceding comma (true for every member after the first in a valid object — the branch only runs on `from_str`-Ok documents); if the scan cannot prove it, `Err(Rebuild)` fail-safe. Invalid-JSON truncation path (:152-207) untouched.

**Verify**:
```bash
cargo test --workspace --lib toolcall_bad_filepath
```
Expected: B7's two inputs come out with `size`/`x` byte-identical AND first-wins `/a`; u64::MAX control unchanged; pretty-printed input keeps its formatting; existing dup/first-wins/truncation tests green (any test pinning serde-normalized OUTPUT FORMAT for dup docs must be re-pinned to verbatim bytes — record in the tracker if one existed).

**Commit**: `[proxy][P4][T7][fixes] repair dup filePath by byte surgery, not a lossy round-trip`

### T8: Stop misclassifying deep-but-valid arguments as malformed

**File**: `src/fixes/toolcall_bad_filepath_fix.rs`

**What to do**: `is_malformed` (:115-117): on a parse error, distinguish serde_json's recursion-limit failure (message starts with "recursion limit exceeded" — the only available marker; class is plain `Syntax`) from a genuine syntax error. Recursion-limit → run the limit-free `top_level_key_count(args, "filePath") > 1` check instead of returning true (deep-but-valid, no dups → NOT malformed; deep WITH dups → malformed, and T7's surgery repairs it limit-free... except the `from_str` branch guard — see After note).

**After note**: with T7 landed, restructure so the surgery path does not require `from_str` success: spans come from the scanner; the surgery output's validity gate uses the scanner/walker discipline rather than `from_str` when the input is recursion-limited. Keep it minimal: if the gate cannot be made limit-free without churn, deep-with-dups stays fail-safe (original bytes, no repair) and `is_malformed` returns false for deep-no-dups only — record which happened in the tracker.

**Verify**:
```bash
cargo test --workspace --lib toolcall_bad_filepath
```
Expected: depth-130 valid args (no dups) → `is_malformed` false, registry leaves them untouched with NO fix attempt (the B8 noise is gone); depth-130 args WITH dup filePaths → repaired or fail-safed per the After-note outcome, never an ERROR log on a merely-deep document.

**Commit**: `[proxy][P4][T8][fixes] deep-but-valid arguments are not malformed`

### T9: Refuse `{}` slots that do not sit at depth 1

**File**: `src/fixes/toolcall_malformed_arguments_fix.rs`

**What to do**: Add a string-aware depth scan over the raw arguments (track `in_string`/escape/brace depth — `{}` inside a JSON string cannot match the regex per the escape invariant, but the scan must not desync on the malformed documents this fix sees): for every regex match, the depth of the `{}` token must be 1. Any deeper slot (or a match while `in_string`) → `Err(Rebuild)` naming the depth ("nested slot at depth N — the bijection only addresses top-level slots"), consistent with the mismatch arms (:104-124). Check BEFORE `candidate_keys` (cheaper refusal first).

**Verify**:
```bash
cargo test --workspace --lib toolcall_malformed_arguments
```
Expected: B9's input → Err, registry forwards the ORIGINAL (pin: output arguments byte-identical); the pure-nested `{`-delimiter variant `{"content":"c","meta":{{}":"/y"}}` → Err; mixed top+nested → Err; the top-level control still fixes; existing nested-string-key test (`test_nested_empty_string_key_is_not_a_slot`) unchanged.

**Commit**: `[proxy][P4][T9][fixes] slot filling refuses nested {} slots`

### T10: Bound augment-backend.timeout_secs

**File**: `src/config/loader.rs` (+ `src/config/validate.rs` if the helper lives there)

**What to do**: In `load_config`'s augment arm (:30-33) add `reject_over("augment-backend timeout_secs", augment.timeout_secs, MAX_TIMEOUT_SECONDS)` — the F12-R2 pattern, exact field name (the field is `timeout_secs`, not the backends' `timeout_seconds`).

**Verify**:
```bash
cargo test --workspace --lib config::
```
Expected: loader test alongside the bounded-sweep pins (loader.rs:1027-1066) — `timeout_secs: 18446744073709551615` → `ConfigError::Validation` naming the field; `timeout_secs: 300` loads; `check-config` CLI on a poisoned config refuses.

**Commit**: `[proxy][P4][T10][config] bound augment-backend timeout_secs like its siblings`

### T11: Single-flight the KV-cache scrape

**File**: `src/proxy/compat.rs`

**What to do**: Per-backend single-flight around `scrape_kv_cache_info` in `kv_cache_info_with_backoff` (:198-241): a static side map `HashMap<String, Arc<tokio::sync::Mutex<()>>>` keyed by `base_url` (bounded by the configured backends); the cold path takes the backend's lock, RE-CHECKS the cache under the lock (a waiter finds the entry installed), then scrapes+writes as today. The read-lock section, the `Failed` backoff, and the write-once rationale stay; fix the comment (:231-238) to describe the fan-out bound honestly (one scrape per backend per backoff window, concurrent cold callers wait and share).

**Verify**:
```bash
cargo test --workspace --lib compat::
```
Expected: new test — N=4 concurrent `kv_cache_info` calls against a mock `/metrics` that counts requests → exactly 1 scrape, all 4 get the info; sequential behavior and the Failed-backoff tests unchanged.

**Commit**: `[proxy][P4][T11][compat] single-flight the KV-cache scrape per backend`

---

## Critical Files

| File | Change | Priority |
|---|---|---|
| `src/proxy/handler.rs` | T1 panic guard, T2 dump bytes, T3 hop-by-hop | P0 |
| `src/proxy/streaming.rs` | T4 accumulator guards | P0 |
| `src/fixes/toolcall_bad_filepath_fix.rs` | T7 byte surgery, T8 recursion-limit verdict | P0 |
| `src/fixes/toolcall_malformed_arguments_fix.rs` | T9 depth-1 slot enforcement | P0 |
| `src/stats/collector.rs` | T5 total_tokens semantics, T6 null-usage guard | P1 |
| `src/config/loader.rs` | T10 augment bound | P1 |
| `src/proxy/compat.rs` | T11 single-flight | P1 |
| `README.md` / `CLAUDE.md` / `config.yaml.default` | T5 doc sync (Rule B6) | P1 |

---

## Open Questions / Risks

1. **Risk: T7 changes the OUTPUT FORMAT of dup-doc repairs** (serde-normalized compact → original bytes verbatim). *Mitigation*: the module contract already promises byte-for-byte for non-dup fields; any test pinning normalized output gets re-pinned deliberately and recorded in the tracker; the client parses arguments as JSON either way.
2. **Risk: T8's recursion-limit marker is a message string** — a serde_json version change could silence the detection. *Mitigation*: the failure mode degrades to today's behavior (noise returns), never to corruption; a test pins the current message shape; comment names the dependency.
3. **Risk: T5 changes exported numbers** (InfluxDB `total_tokens`, `work=`) on Anthropic traffic. *Mitigation*: plan-gate item "fix to a metrics calculation" — this plan IS the plan; the change moves the number toward the two written contracts it violated (collector doc, pitfalls); tests pin the new semantics; README/doc sync in the same commit.
4. **Risk: T11's side-map lock ordering** (cache RwLock vs locks Mutex). *Mitigation*: the locks-map is a std Mutex touched only for a lookup (never held across awaits); the tokio per-backend lock is acquired only outside the cache read lock; the test suite exercises concurrent cold calls.
5. **Question: should the `null`-root behavior change in T1 (verbatim `null` instead of promoted `{"stream": false}`) ship?** *How we'll settle it*: it falls out of the guard being root-type-uniform; the promotion is a silent body rewrite the transparency principle rejects. If the owner disagrees at review, the guard can special-case null back — recorded here so the choice is visible, not accidental.

---

## Verification Checklist

All boxes ticked 2026-12-08 at close; evidence = the tracker's Evidence table (per-task rows +
the FINAL rows) unless named inline.

- [x] T1: B1 curls (`[1,2,3]`, `"hi"`, `42`, `true`, `/v1/messages` array) → no panic line in the proxy log, proxy answers its own backend-error path; object-root stream-rewrite tests green; null-root verbatim pinned — FINAL live re-run: 6 requests, all HTTP 502 (own backend-error path), 0 panic lines, /health 200; `non_object_json_roots_on_completion_paths_forward_verbatim` green
- [x] T2: live dump with fake mode + client `stream:true` → dumped `req.*` shows `"stream": false` — FINAL live re-run: `req.json` shows `"stream": false`
- [x] T3: mock-backend test → `Connection`/`TE`/`Transfer-Encoding` absent at the backend, custom headers present — `hop_by_hop_request_headers_never_reach_the_backend` (handler.rs:4298) green in the final suite
- [x] T4: four malformed-chunk pins in `streaming::` tests → no panic, accumulators sane; pre-existing merge tests green — the 4 pins green in the final suite
- [x] T5: Anthropic cache-shape test → total_tokens 60_600 and total_tps reconciles; no-cache Anthropic tests unchanged; docs synced in the same commit — `anthropic_total_tokens_spans_the_cached_prefix_and_reconciles_with_total_tps` green; docs in the T5 commit
- [x] T6: merge usage→null test → usage survives — the T6 pin green in the final suite
- [x] T7: B7 inputs → number bytes verbatim + first-wins; pretty-print formatting preserved — FINAL scratch re-run verbatim + first-wins; `test_duplicate_filepath_repair_preserves_formatting` green
- [x] T8: depth-130 no-dup args → no fix attempt, no ERROR log; deep-dup outcome recorded per After-note — `deep_but_valid_arguments_are_not_malformed` green (false → no attempt); outcome = minimal (b), tracker Notes
- [x] T9: B9 input + `{`-delimiter variant + mixed → original bytes forwarded; top-level control still fixes — 3 pins green + FINAL scratch re-run
- [x] T10: huge `timeout_secs` → ConfigError::Validation naming the field; normal value loads — pin green + FINAL CLI re-run (exit 1 naming the field; 300 loads)
- [x] T11: 4 concurrent cold calls → exactly 1 scrape at the mock, all callers served — pin green + regression check (lock removed → 4 scrapes, test fails)
- [x] All: gate legs runnable on this box pass on the final commit (check/clippy-default/fmt/test-lib); the two `--features influxdb` legs remain unsatisfiable here (standing constraint) — stated, not implied — FINAL gate re-run green (982 tests); code state == the T11 commit, the close commit touches only `context/` markdown; influxdb legs unsatisfiable (OpenSSL 4, pitfalls.md Toolchain)
- [x] All: every B1-B11 reproduction re-run against the FINAL build (scratch crate + live binary), outputs in the tracker's Evidence table — FINAL rows: scratch REPRO1/2/3, live B1/B2, CLI B10; B3/B4/B5/B6/B11 reproduce as suite tests (the 982-test run IS the re-run)
- [x] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read — `context/distilled.md` (new) + `context/pitfalls.md` "Fix-layer scanning and serde_json verdicts" (3 entries)
- [x] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C) — this commit
