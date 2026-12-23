<!-- hands-plan:v1 2026-12-08 -->
# distilled.md — confirmed facts, tagged by how they are known

Routing + provenance: `context/AGENTS.md`. [SOURCE] = read in the cited source this session;
[OBSERVED] = ran it on this box; never upgrade a tag without doing the work. Split into
`distilled/<topic>.md` past ~40 KB. Harvested from Plan 04 (bug-hunt wave), 2026-12-08.

## serde_json (1.0.149, the version this tree pins)

- **[SOURCE] String `IndexMut` on a `Value` panics unless the root is an object or `Null`.**
  `index_or_insert` (`serde_json-1.0.149/src/value/index.rs:96-104`) promotes ONLY
  `Value::Null` to an empty object; every other non-object root (array, string, number,
  bool) hits `panic!("cannot access key {:?} in JSON {}", ...)`. Any `json["key"] = value`
  on a body whose root type you did not verify is a network-reachable panic — guard the
  root first. [OBSERVED 2026-12-08] the proxy panicked exactly this way on `[1,2,3]` /
  `"hi"` / `42` / `true` request roots before Plan 04 T1 guarded them (curl exit 52).

- **[SOURCE] Parse recursion limit: nesting depth ≥128 fails.** Message shape:
  `recursion limit exceeded at line 1 column N` — N is where the parser's budget ran out,
  NOT the document depth — `is_syntax()` true, class `Syntax`. Depth-128 and depth-130
  arrays both fail (▶ scratch crate `deep` bin, 2026-12-08). A deep-but-VALID document is
  therefore indistinguishable from a syntax error to `from_str` alone; see
  `pitfalls.md` "Fix-layer scanning" before building verdicts on `from_str`.

- **[OBSERVED 2026-12-08] `src/fixes/json_scan.rs`'s walkers are limit-free.**
  `top_level_key_count` / `top_level_key_spans` / `depth1_keys` walk via serde's streaming
  `MapAccess`/`IgnoredAny`, which does NOT enforce the Value-parser depth limit: a
  depth-130 object returns its true key count (2 filePaths) where `from_str` fails
  (Plan 04 T8 diagnostic). Structure scans can answer on documents `from_str` rejects.

- **[SOURCE] The scanner decodes `\uXXXX` escapes in keys**: `file\u0050ath` compares
  equal to `filePath` (`src/fixes/json_scan.rs:154-155`, `:251-252` — escaped keys resolve
  via serde, plain tokens compare raw). Duplicate detection sees through escape
  obfuscation; pinned by `test_buffered_escaped_key_duplicate_first_wins`.

## tokio / reqwest

- **[SOURCE] `tokio::time::sleep` clamps huge durations instead of overflowing.**
  `tokio-1.49.0/src/time/sleep.rs:123-131`: `Instant::now().checked_add(duration)`; on
  `None` it sleeps to `Instant::far_future()`. A reqwest `.timeout(Duration::from_secs(u64::MAX))`
  never panics — it silently means "never times out". Huge-timeout config bugs are
  consistency/semantics bugs, not crash bugs (why Plan 04 T10's bound is a consistency
  fix; the plan's Rejected Claims recorded the refutation).

## llama-proxy fix layer

- **[SOURCE] `FixAction::detected()` is true for BOTH `Fixed` and `Failed`**
  (`src/fixes/mod.rs:132-134`). "A fix was attempted" ≠ "a fix succeeded": a fail-safe
  repair records `Failed` and the registry keeps the ORIGINAL bytes. Operator signals
  keyed on `detected()` include failed attempts by design.

- **[SOURCE] Hop-by-hop request-header skipping has TWO implementations.** The response
  direction consults `is_hop_by_hop_header` (`src/proxy/handler.rs`); the request direction
  got its own set in Plan 04 T3 (`forwards_to_backend` now also skips TRANSFER_ENCODING).
  The `proxy_passthrough` inline loop still has its own HOST/AUTHORIZATION-only skip set —
  a known follow-up row in Plan 04's tracker, not yet unified.

## Augmenting requests

- **[OBSERVED 2026-12-23] Text the proxy adds to a message has to be added again on every later request.** The client never sees
  it and sends the old message back without it, so the prompt changes at that message and the backend's prefix cache is lost from
  there. Calling the side model once per turn is not enough. `src/augment.rs` `TurnMemory` holds the bytes (Plan 06 replay).

- **[DOC] On `/v1/messages`, `role: "user"` does not mean a user wrote it.** Tool results are user messages, sometimes with extra
  text blocks beside them. "The last user message" is the wrong anchor there; `user_turns` in `src/augment.rs` skips any message
  holding a `tool_result` block.
