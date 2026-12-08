# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

`llama-proxy` is an HTTP reverse proxy for **OpenAI-compatible LLM servers — vLLM, llama.cpp, or any compatible server** — that:
- Proxies requests to the backend's OpenAI-compatible API
- Fixes malformed LLM responses (specifically tool call issues from models like Qwen3-Coder)
- Collects and logs performance metrics (tokens/sec, timing, context usage)
- Exports metrics to external systems (InfluxDB)

**Framing:** vLLM is the primary documented backend; llama.cpp and any OpenAI-compatible server remain fully supported, and the `llama-proxy` name is historical. This is a documentation re-framing (re-ordering plus pointer corrections) — **no proxy behavior changed**.

### Client Compatibility

The proxy sits between **an LLM backend (vLLM, llama.cpp, or any OpenAI-compatible server)** and AI client tools, supporting:

**Supported Clients:**
1. **Claude Code CLI/TUI** (upstream: [anthropics/claude-code](https://github.com/anthropics/claude-code) — not vendored here) - Anthropic's official Claude CLI
2. **Opencode CLI/TUI** (upstream: [sst/opencode](https://github.com/sst/opencode) — not vendored here) - Open-source AI coding assistant
3. **AnythingLLM** - Desktop AI app whose LocalAI provider speaks the OpenAI chat API and
   probes `POST /api/models/vram-estimate`, an endpoint no backend implements, so the proxy
   answers it itself (see the AnythingLLM block under "API Standards Supported")

**API Standards Supported:**
- ✅ **Vanilla OpenAI Chat Completions API** (`/v1/chat/completions`)
  - Standard request/response format
  - Streaming via Server-Sent Events (SSE)
  - Tool calls in OpenAI format with index-based accumulation
  - All standard parameters (temperature, top_p, max_tokens, etc.)

- ✅ **vLLM Extensions** (primary documented backend)
  - Per-request `metrics` object carrying the measured prefill/generation tokens/sec split —
    present only when vLLM runs with `--enable-per-request-metrics`; otherwise vLLM sends
    `metrics: null` and the proxy falls back to the wall-bounded floor (`tg>=`) plus a cost rate
    (`work=`), never a fabricated split (`src/stats/collector.rs`)
  - `/v1/models` `max_model_len` is the advertised context window for backends that serve no
    `/props` (i.e. everything except llama.cpp), chosen by `preflight::select_max_model_len` —
    never `data[0]` (`src/proxy/context.rs`)
  - `vllm:cache_config_info` gauge, surfaced as the nested `vllm` object of the AnythingLLM
    `vram-estimate` answer (`src/kv_labels.rs`)

- ✅ **llama.cpp Extensions**
  - `timings` object for performance metrics (prompt_n, predicted_n, tokens/sec)
  - `/props` endpoint for server properties (n_ctx, model info)
  - `/slots` endpoint for KV cache monitoring
  - Extended sampling parameters (mirostat, DRY sampling, etc.)

- ✅ **Opencode Extensions** (full type-safe support)
  - **Request parameters**: `reasoning_effort`, `verbosity`, `thinking_budget` (pass-through to backend)
  - **Response fields**: `reasoning_text` / `reasoning_opaque` in messages and deltas
  - **Extended usage**: `completion_tokens_details` with `reasoning_tokens`, `accepted_prediction_tokens`, `rejected_prediction_tokens`
  - **Streaming support**: Proper accumulation of reasoning fields in SSE chunks
  - **Metrics tracking**: Extended token counts logged and exported to InfluxDB
  - **Note**: llama.cpp models don't generate these fields, but proxy preserves them for forward compatibility

- ✅ **AnythingLLM Management Endpoint** (`POST /api/models/vram-estimate`, proxy-answered)
  - `route()` has an early guard, before the `match (method, routed)`, that tests BOTH
    `uri.path()` and the `strip_path_prefix`-stripped `routed` view; `handle_vram_estimate()`
    owns the response and no branch forwards this request
  - `context_length` (tokens) is the ONLY field the client reads. It comes from the same
    context cache startup preflight warms (`src/backends/preflight.rs`), i.e. the backend's own
    advertised window: `/props` `n_ctx`, else `/v1/models` `max_model_len`
  - A nested `vllm` object carries the seven memory-relevant labels scraped from the backend's
    `vllm:cache_config_info` gauge, as strings, and appears ONLY when the backend serves that
    gauge (absent for llama.cpp). `engine` is a series selector and is deliberately not surfaced
  - The byte/VRAM fields of that endpoint's schema are intentionally absent because they are not
    obtainable over vLLM's HTTP surface (the engine prints its KV-cache memory figure to stdout
    while profiling, and serves no such value). State it as a deliberate omission: the shim
    answers a context-window question and estimates no VRAM
  - No advertised window means the proxy's OWN 404 (`vram_estimate_context_unknown`), never a
    fabricated number. A malformed body yields the empty model, never a 500
  - Accepted limitations, documented not repaired: the window is per backend node, not per model,
    so a multi-model server reports one number for all of them; and a `model` matching no backend
    mapping still 503s at load-balancer selection, before the shim runs
  - Operator-visible consequence: AnythingLLM previously assumed an 8192-token window and now
    gets the real one
  - Both outcomes log at `debug!`, off by default, so `/proxy/metrics` carries
    `llama_proxy_vram_estimate_served_total` and `llama_proxy_vram_estimate_unknown_total` as
    the only operator-visible signal of what the shim did

**Key Compatibility Principles:**
1. **Transparent Pass-Through**: Unknown fields in requests/responses are preserved (forward compatibility)
2. **No Modification of Standard Fields**: OpenAI-compliant fields passed unmodified
3. **Extension Preservation**: Client-specific extensions preserved even if not used by backend
4. **Fix Layer Isolation**: Response fixes applied without breaking API contract
5. **Honest Local Answers**: when no backend implements a client endpoint, the proxy answers it
   from data that backend did advertise and omits the rest. It never leaves a 404 the client
   misreads, and never invents a figure to fill out a schema it cannot source

**Detailed Client Documentation:**
See `../context/opencode_claude_llama_notes.md` for comprehensive details on:
- Request/response formats for each client
- Streaming behavior and SSE format
- Tool call accumulation patterns
- Context window calculations
- Testing procedures
- Known issues and workarounds

**Architecture Insight:**
The proxy is designed as a **transparent interceptor** that:
- Routes all requests to llama.cpp backend unchanged
- Applies fixes to complete responses (the fix layer runs on the buffered body;
  `fake` mode - the default - fetches ONE complete JSON from the backend, runs the
  fix layer, then synthesizes the SSE stream from the fixed body; `passthrough`
  forwards the backend's SSE bytes verbatim, where fixes DETECT but do NOT repair)
- Collects metrics from llama.cpp-specific extensions
- Maintains full OpenAI API compatibility for maximum client support

## Build, Run, and Test Commands

```bash
# Build the project
cargo build
cargo build --release

# Run tests (unit tests are embedded in source files)
cargo test

# Run a specific test
cargo test <test_name>

# Run with logging
RUST_LOG=debug cargo run -- run --config config.yaml

# CLI commands
cargo run -- run --config config.yaml                    # Start proxy server
cargo run -- run --debug --port 8066                     # With debug logging
cargo run -- list-fixes --verbose                        # List available fixes
cargo run -- check-config --config config.yaml           # Validate config
cargo run -- test-backend --config config.yaml           # Test backend connection

# Before first run, create config from template
cp config.yaml.default config.yaml
```

## Architecture

### Core Components

**proxy/** - HTTP server and request handling
- `server.rs`: Axum server setup, ProxyState with shared config/registry/exporters
- `handler.rs`: Request router with pass-through endpoints (/props, /slots, /health, /v1/models, /metrics)
- `streaming.rs`: SSE pass-through stream forwarding (passthrough mode) — forwards backend bytes verbatim; fixes DETECT only, never repair
- `context.rs`: Fetches the backend's advertised context window (`context_total`) for stats —
  `/props` `n_ctx` first, else `/v1/models` `max_model_len` (NOT `/slots`, which carries only
  `context_used`). Cached per `backend_url` behind a 600s TTL and evicted the instant a backend is
  marked failed, so a backend restarted with a different `-c` is picked up rather than pinned
  forever. Every probe is bounded by `CONTEXT_PROBE_TIMEOUT` (2s total) and carries the node
  `api_key`, matching startup preflight; the cold `/v1/models` fallback uses the SAME selection as
  preflight (`preflight::select_max_model_len`), never `data[0]`. Never blocks a request: a wedged
  backend counts `context_probe_timeout_total`, a failure evicts and counts `context_cache_evictions_total`.
- `compat.rs`: Client-management-endpoint shims. Today one endpoint (AnythingLLM's
  `vram-estimate`), its path predicate, its two bounded probes, and the honest body builder
- `kv_labels.rs`: Pure parser for the backend's `vllm:cache_config_info` label line; values
  stay strings, and `None` (never an empty Some) is what the scrape cache keys on

**fixes/** - Pluggable response fix system
- `mod.rs`: Defines `ResponseFix` trait with `applies()` and `apply()` methods
- `registry.rs`: Registry pattern for managing multiple fixes, enable/disable per fix
- Individual fix modules (e.g., `toolcall_bad_filepath_fix.rs`)
- Each fix implements: name, description, applies check, and apply logic
- Fixes run on complete responses (`apply()`); there is no streaming fix API —
  the per-chunk `apply_stream()` machinery was deleted (21f0548)

**stats/** - Metrics collection
- `collector.rs`: `RequestMetrics` struct, calculates tokens/sec, context usage, extended token details
- `formatter.rs`: Formats metrics as pretty/json/compact for logging (includes reasoning tokens when present).
  The compact head is `rate group, dur, ctx, tok, model, stream, finish` (order set 2026-11-21 so
  decode is the head's first glyph; `model=` is the only free-form cell and everything left of it is
  immune to it; README's `cut -c` table carries the offsets). The throughput cell is three-tier: a
  backend-SOURCED split prints `tg=<tok/s> pp=<k tok/s>`
  (only llama.cpp's `timings.predicted_per_second` is engine-computed; every other rate on that
  line is the proxy dividing backend durations and counts -- the note at the `has_timing_split`
  writer in `collector.rs` is authoritative); otherwise `tg>=<tok/s> pp=n/a work=<tok/s>` (a
  wall-bounded FLOOR on decode, plus a COST rate - never present either as engine speed);
  `tg=n/a pp=n/a` when no output tokens were counted.
  `cache=N` prints when the backend reported prefix-cache hits; it discounts the `pp` numerator
  only, never `work`. These lines carry the `llama_proxy::stats` log target.
- **The two compact rate cells CLAMP; nothing else does.** `tg`/`tg>=` print at most
  `999.9` tok/s and `pp` at most `99.99k` (99,990 tok/s) — the largest values whose
  *rendering* fits each cell (the decode value field is 5 cells on every tier that prints
  one, which is what makes 999.9 one ceiling for both tiers rather than one per tier).
  What makes the clamp honest, and what has to be preserved with it: the decision lives in
  ONE site, `rate_group_with_clamps`, which returns the group **and** a `Vec<ClampReport>`;
  `exporters/mod.rs::count_rate_clamps` turns those reports into
  `llama_proxy_tg_clamped_total` / `llama_proxy_pp_clamped_total` (exact) on /proxy/metrics
  plus a WARN on the sampled cadence the prefill canary uses; `json`, the `pretty` box and
  every exporter see the RAW value; the clamped predicate is "the rendering would not fit",
  not `v > ceiling`, so ordinary rounding never inflates the counters; non-finite values
  render as `inf`/`NaN` rather than as a ceiling (`f64::min` swallows NaN — same rule as the
  `dur` cell). `ctx=`, `tok=` and `finish=` are counts and diagnostics, not rates with a
  stated supported range, and still WIDEN instead of saturating
  (`an_over_wide_context_is_never_clamped`). Do not "fix" `tps_side` toward the compact
  line: the pretty box has no declared maximum and reports nothing, so clamping there would
  be silent by construction, which is the sin that comment names.
- **Of the four head shapes that existed on 2026-11-21, the last two follow the trim to an
  18-cell rate group: head 124, tail from cell 126.** The group's fixed total is now what stops
  a rate from moving the columns — the head can still widen at `ctx=`, `tok=` and `finish=`.
  `the_readme_offset_table_matches_this_build`
  pins README's table to `HEAD`/`HEAD_CELLS`, so a geometry change that skips README fails a
  test; the counters `llama_proxy_tg_clamped_total` / `llama_proxy_pp_clamped_total` are
  process-global, reset on restart, and never exported. **They are gated three deep, and a reader
  who misses that reads a zero as health:** `stats.enabled: true` (no sample is built without it),
  `stats.format: compact` (the only format that clamps, so the only one that counts), and the
  exporter's own `has_throughput_signal()` filter (a sample skipped for reporting no tokens and no
  rate is never logged, so never counted — reconcile with
  `llama_proxy_metrics_export_skipped_total`). Both HELP texts say this on `/proxy/metrics` itself.
  **These bullets are a restatement, not the authority:** the bar any proposal must clear to
  change a head cell's width, the head's order, or a clamp is `context/plans/RULES.md` P4 (the
  geometry is frozen there, and P4 anchors it to the compact writer's own field widths —
  `HEAD`/`HEAD_CELLS` are the test module's contract, not the source).
- Metrics collected for both streaming and non-streaming requests
- Context usage calculated from model's KV cache via /slots endpoint
- Extended metrics: reasoning_tokens, accepted_prediction_tokens, rejected_prediction_tokens (Opencode/Copilot)
- Endpoint counters are not part of `RequestMetrics`: the shim's `vram_estimate_served_total`
  and `vram_estimate_unknown_total` live on ProxyState and render on /proxy/metrics only
- The context probe and reprompt engine add process-global counters that likewise render only on
  /proxy/metrics (never an exporter; all reset on restart): `context_probe_timeout_total`,
  `context_cache_evictions_total` (plus the pre-existing `context_cache_stale_skips`), and the
  reprompt outcomes `reprompt_skipped_read_only_total` / `reprompt_triggered_total` /
  `reprompt_exhausted_total`

**exporters/** - Remote metrics export
- `mod.rs`: `ExporterManager` with pluggable exporter trait
- `influxdb.rs`: InfluxDB v2 exporter (bounded writer queue; one write per
  sample since tasks 81/84 - there is no batching)
- Exporters run async after request completes
- The shim's two `vram_estimate` counters never reach an exporter: they are endpoint totals
  on ProxyState, not per-request samples

**api/** - Type definitions
- `openai.rs`: OpenAI API types with Opencode extensions (reasoning fields, extended usage)
- `llama.rs`: llama.cpp specific types
- Shared between request parsing and response handling
- All extension fields use `Option<T>` with `#[serde(skip_serializing_if = "Option::is_none")]` for backward compatibility

**config/** - YAML configuration
- `mod.rs`: Main AppConfig struct
- `loader.rs`: Loads from file, validates structure
- Supports CLI overrides for port, backend host/port

### Key Patterns

**Registry Pattern for Fixes**: `FixRegistry` stores `Arc<dyn ResponseFix>` allowing dynamic enable/disable without recompilation. Fixes are checked with `applies()` before calling `apply()`.

**Streaming vs Non-Streaming**: In `fake` mode (default) the proxy fetches ONE complete
JSON from the backend, runs the fix layer on that buffered body, then synthesizes the SSE
stream from the fixed body (`src/proxy/synthesis.rs`). In `passthrough` mode the backend's
SSE bytes are forwarded verbatim (OpenAI `/v1/chat/completions` with `stream: true` only);
fixes DETECT but do NOT repair on that path. Both modes run fixes on buffered requests.

**Stats Collection Flow**:
1. Parse request JSON to extract prompt tokens
2. After response, extract completion tokens and timing
3. Read context_total from the per-backend cache (probed from /props, else /v1/models — see
   `context.rs`); `context_used` comes from /slots. context_percent = context_used / context_total.
4. Calculate metrics (tokens/sec, context percentage). Three tiers, best available
   wins, and only tier 1 is a measurement:
   - `prompt_tps`/`generation_tps` with `has_timing_split = true` - from the backend
     (llama.cpp `timings`, vLLM `metrics`; vLLM needs `--enable-per-request-metrics`)
   - `decode_tps_min` = completion/wall - always computed, ALWAYS a floor (its
     denominator contains prefill, network and fake-mode synthesis). Never sets
     `has_timing_split`, and the compact line prints it as `tg>=`
   - `total_tps` = (prompt+completion)/wall - a COST rate. On a long-context agent turn
     with a short completion it reads in the thousands while decode runs in the tens.
     Printed as `work=`; kept on the wire because it reconciles with `sum(total_tokens)`.
     Computed as `total_tokens / wall`; on the Anthropic shape `input_tokens` is DISJOINT
     from the cache fields, so `total_tokens` adds `cache_read`/`cache_creation` and the
     "prompt" component spans input+cache (OpenAI's `prompt_tokens` subsumes them).
   Never print a derived number as a measurement, and never reinstate the hardcoded
   20/80 prefill/decode split that used to live here. (This is not in conflict with the
   compact line's rate CLAMP: that never re-labels a figure, it caps a column at a declared
   maximum the operator set, says so in a counter and a WARN, and leaves the number itself
   unbounded in the record. "Do not present arithmetic as an engine measurement" and "do not
   let a fixed-width column silently truncate one" are different rules; see the clamp bullet
   under `stats/` above.)
   `cached_tokens`/`cache_creation_tokens` are optional. `context_used` is KV occupancy:
   `timings.prompt_n` / `slot.n_tokens` when available, else `prompt_tokens` - except on
   the Anthropic shape, where `input_tokens` EXCLUDES `cache_read_input_tokens` and
   `cache_creation_input_tokens`, so `extract_usage` sums the three (OpenAI's
   `prompt_tokens` already subsumes them and must NOT be added to).
   Every one of these is 0/absent = "not reported", never "measured zero".
5. Format and log to stdout
6. Export to remote systems asynchronously

**Async Architecture**: Uses tokio runtime, reqwest for HTTP client, axum for server. All handlers are async, exporters spawn tokio tasks.

## Testing

Tests are embedded in source files using `#[cfg(test)]` modules. Run with `cargo test`.

Key test files:
- `src/fixes/registry.rs`: Fix registration and enable/disable logic
- `src/fixes/toolcall_bad_filepath_fix.rs`: Fix application logic
- `src/stats/collector.rs`: Metrics calculation
- `src/config/loader.rs`: Config parsing

**Testing with Real Clients:**
```bash
# Test with Claude Code (point it at the proxy instead of the backend directly)
# Configure in Claude Code settings to use http://localhost:8066 as base URL

# Test with Opencode
# Configure Opencode to use http://localhost:8066 as OpenAI-compatible endpoint

# Manual API testing (simulates client behavior)
# Non-streaming request
curl -X POST http://localhost:8066/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{"model":"qwen3","messages":[{"role":"user","content":"Hello"}]}'

# Streaming request
curl -X POST http://localhost:8066/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{"model":"qwen3","messages":[{"role":"user","content":"Count to 5"}],"stream":true}'

# Tool call test
curl -X POST http://localhost:8066/v1/chat/completions \
  -H "Content-Type: application/json" \
  -d '{"model":"qwen3","messages":[{"role":"user","content":"Get weather"}],"tools":[{"type":"function","function":{"name":"get_weather","parameters":{"type":"object","properties":{"location":{"type":"string"}}}}}]}'
```

**Reference Implementation:**
For understanding how clients interact with the API:
- Claude Code client code: upstream [anthropics/claude-code](https://github.com/anthropics/claude-code) (TypeScript/Node.js) — not vendored here
- Opencode client code: upstream [sst/opencode](https://github.com/sst/opencode) (TypeScript) — not vendored here
- llama.cpp server API: `vendor/llama.cpp/tools/server/` (C++) — read-only checkout, never `git add` (see `context/plans/RULES.md` P3)
- vLLM OpenAI API source: `vendor/vllm/vllm/entrypoints/openai/` (Python) — read-only checkout, never `git add` (see `context/plans/RULES.md` P3)
- Comprehensive client notes: `../context/opencode_claude_llama_notes.md`

## Configuration

The proxy requires `config.yaml` (copy from `config.yaml.default`). Key settings:

- `server.port`: Proxy listen port (default: 8066)
- `backend.url`: backend server location (single-backend mode; the default config targets llama.cpp at `http://localhost:8080`)
- `fixes.enabled`: Global fix toggle
- `fixes.modules.<name>.enabled`: Per-fix toggle
- `stats.enabled`: Enable metrics logging
- `stats.format`: pretty | json | compact
- `exporters.influxdb.enabled`: Enable InfluxDB export

<!-- hands-plan:begin v1 -->
## Plans & Context

`context/` is this project's living memory and `context/plans/` its plan system.
**`context/plans/RULES.md` is authoritative** — where this file and RULES.md disagree, RULES.md wins.

- **Before non-trivial work:** read `context/plans/RULES.md` in full (its first table says what
  needs a plan), then `context/plans/SERIES.md` (active plans, next free number, north star).
  New plan = copy `NN_example.md` + `NN_example_tracker.md`, register it in SERIES.
- **Working a plan:** follow the tracker's Resume Instructions → pass the project gate
  (Rule A) → commit `[proxy][P<n>][T<n>][<topic>] <summary>` with the tracker row in the
  same commit. One task per commit.
- **Git:** never push; no co-author trailers; history is append-only — fix a bad commit with a
  new one, and chain `edit && git commit`.
- **Knowledge:** read `context/AGENTS.md` for what lives where; record findings as you go, and
  harvest them before a plan moves to `completed/`.
- **Current state lives in `SERIES.md`**, not in this file.
- **Honesty:** never claim something is done, verified or recorded unless it is — on disk, in the
  command output.
<!-- hands-plan:end -->

## Adding New Features

**New Fix Module**:
1. Create `src/fixes/my_fix.rs` implementing `ResponseFix` trait
2. Register in `create_default_registry()` in `src/fixes/mod.rs`
3. Add config section to `config.yaml.default`
4. Implement `apply()` on the complete JSON response. There is no per-chunk
   streaming API to implement: the legacy `apply_stream()` machinery was deleted
   (21f0548); `fake` mode synthesizes SSE after the fix layer ran, `passthrough`
   forwards backend bytes untouched.

**New Exporter**:
1. Create `src/exporters/my_exporter.rs` implementing `MetricsExporter` trait
2. Add initialization in `src/main.rs` run_proxy()
3. Add config section to `config.yaml.default`

**New Metric**:
1. Add field to `RequestMetrics` in `src/stats/collector.rs`
2. Update calculation logic in `from_response()` or `merge_stream_stats()` (the per-chunk streaming stats accumulation)
3. Update formatters in `src/stats/formatter.rs`
4. Add to InfluxDB fields in `src/exporters/influxdb.rs`

## Streaming Fixes: No Per-Chunk Delta Calculation (Important!)

**The legacy per-chunk delta machinery was DELETED by big-fix 29 (21f0548).**
`ToolCallAccumulator`, the `ResponseFix` streaming methods, the
`FixRegistry::apply_fixes_stream*` family, `calculate_completion_delta` +
`safe_completion`, and the per-fix streaming overrides had zero production
callers and were removed wholesale (it flagged this section for docs sync).
Do not reintroduce delta subtraction against client-accumulated SSE chunks.

**Current reality** (authoritative wording lives in the `streaming:` block of
`config.yaml.default` and the streaming docs in README.md):

- **fake mode (default)**: the proxy fetches ONE complete JSON from the
  backend, runs the fix layer on that buffered response, then synthesizes the
  SSE stream from the FIXED body (`src/proxy/synthesis.rs`). The proxy emits
  every synthesized chunk itself, so no client-side delta accumulation can
  corrupt a repair. Chunk pacing/size are configured via `synthesis:`
  (`chunk_delay_ms`, `chunk_size_chars`).
- **passthrough mode**: the backend's SSE bytes are forwarded verbatim
  (OpenAI `/v1/chat/completions` with `stream: true` only). On that path fixes
  DETECT but do NOT repair — patching partial deltas is the corruption class
  the deleted machinery courted — and reprompt cannot run (it needs the
  complete body). Both still apply to buffered requests.

**Testing the streaming paths**: fix logic via `cargo test fixes::`; stream
behavior via the curl recipe in README "Is it really streaming?" (fake emits
everything at once after the backend finishes; passthrough trickles).

## Maintaining Client Compatibility

When modifying the proxy, ensure these compatibility requirements:

**MUST Preserve:**
- ✅ All standard OpenAI API fields (model, messages, temperature, etc.)
- ✅ Tool call format and IDs
- ✅ Finish reason values (stop, length, tool_calls, content_filter)
- ✅ Token counts in usage object (including extended details like reasoning_tokens)
- ✅ Message ordering and structure
- ✅ Reasoning fields (reasoning_text, reasoning_opaque) in both messages and streaming deltas
- ✅ Unknown request/response fields (pass-through)
- ✅ The shim's body shape for `/api/models/vram-estimate`: `model`, `context_length`,
  `model_max_context`, `context_note`, plus `vllm` only when the backend exposed the gauge.
  Never an `id` key (the client does `{id, ...est}` and would overwrite the id it already bound
  from `/v1/models`), and never a byte/VRAM key

**MUST NOT:**
- ❌ Modify standard OpenAI field values
- ❌ Strip or rename fields from requests/responses
- ❌ Reorder tool_calls array or change indices
- ❌ Alter streaming chunk format (SSE protocol)
- ❌ Change Authorization header behavior
- ❌ Break backward compatibility without versioning

**Scope note on the one place a backend-reported number is changed:** the compact stats
line's `tg`/`pp` cells clamp a rate to their own ceilings. That is a **display cell**, not
the API surface — nothing the client receives is touched, and the metrics record
(`stats.format: json`, the pretty box, every exporter's payload) carries the value the
backend reported, unbounded. The rule against modifying standard field values is about the
wire contract; a capped ASCII column in an operator log line is outside it, provided the
three escape hatches stay in place: the raw value in the machine-readable format, an exact
counter, and a WARN. A clamp without all three would be the same act as editing a response
field, and `rates_past_their_ceiling_clamp_and_report` is what asserts the record stays raw.

**Testing Checklist for Changes:**
1. Run unit tests: `cargo test`
2. Test non-streaming requests with curl
3. Test streaming requests (verify SSE format)
4. Test tool calls (both streaming and non-streaming)
5. Verify metrics collection still works
6. Check that unknown fields pass through
7. Optionally: Test with real Claude Code or Opencode client

**When in Doubt:**
- Consult `../context/opencode_claude_llama_notes.md` for client behavior
- Check upstream [sst/opencode](https://github.com/sst/opencode) for Opencode implementation patterns — not vendored here
- Review `vendor/llama.cpp/tools/server/README.md` for backend API (read-only checkout, never `git add`; see `context/plans/RULES.md` P3)
- Prefer pass-through over modification (transparency principle)
