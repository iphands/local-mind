# Plan 06 — Augmenter base repair

> **Status**: in-progress
> **Created**: 2026-12-23
> **Depends on**: N/A
> **Goal**: The augmenter never fails a request, never loses request fields, asks the side model once per user message, and keeps every earlier message byte-identical.
> **Agent**: implementation agent

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: Repair the four defects of today's `augment-backend` before any new augmentation is built on it.

**Deliverables**:
1. A side-model failure forwards the request without the extra context (today: 502).
2. Injection edits the raw JSON for both APIs, so `reasoning_content` and every unknown field survive.
3. One side call per user message, its block remembered and put back on every later request.
4. Counters on `/proxy/metrics`, README, and a before/after replay through the real binary.

**Estimated effort**: Small–Medium (half day)

---

## Scope

**In**: `src/augment.rs`, the augment block of `src/proxy/handler.rs`, `/proxy/metrics`, README, `config.yaml.default` comments.
**Out**: new augmentations; anything about thinking budgets or `reasoning_effort` (owner decision 2026-12-23); the
owner's live `config.run-two.yaml`; the prompts under `augmenter/`; the reprompt engine.

---

## Context

The owner picked "repair the base items" from the augmentation review of 2026-12-23. `config.run-two.yaml` has the augmenter on.

### Pre-Identified Bug/Issue

A replay of a three-turn agent conversation through the real binary (`7698113`) with a fake side model that words every
answer differently. `prior_messages_unchanged=a/b`: of the `b` messages in the previous request, the first `a` arrive
identical in this one. Anything below `b/b` is prefix cache thrown away.

```text
$ python3 replay.py proxy-before openai
turn1 step1              http=200 side_calls=+1 prior_messages_unchanged=- thinking_kept=0 augs=1
turn1 step2              http=200 side_calls=+1 prior_messages_unchanged=0/1 thinking_kept=0 augs=1
turn1 step3              http=200 side_calls=+1 prior_messages_unchanged=0/3 thinking_kept=0 augs=1
turn2 step1              http=200 side_calls=+1 prior_messages_unchanged=0/5 thinking_kept=0 augs=1
turn2 step2              http=200 side_calls=+1 prior_messages_unchanged=6/7 thinking_kept=0 augs=1
turn3 step1 (side down)  http=502 side_calls=+1 prior_messages_unchanged=- thinking_kept=0 augs=-
turn3 step2 (side down)  http=502 side_calls=+1 prior_messages_unchanged=- thinking_kept=0 augs=-
turn3 step3 (side up)    http=200 side_calls=+1 prior_messages_unchanged=6/9 thinking_kept=0 augs=1
$ python3 replay.py proxy-before anthropic
turn1 step1              http=200 side_calls=+1 prior_messages_unchanged=- thinking_kept=0 augs=0
```

- `side_calls=+1` on every step, not every user message.
- `thinking_kept=0`: `reasoning_content` was sent on every assistant message and none reached the backend.
- `turn2 step1` is `0/5` because turn 1's block vanishes once turn 2's message is the last one. Calling once per turn alone
  would not fix this; earlier blocks have to be put back.
- Anthropic with plain-string `content`: the side model is called, the typed parse fails, the answer is discarded.

### Why remember the block, keyed by the side model's input

The side model samples, so asking twice gives two texts. The block is remembered under a hash of exactly what the side
model is shown: the text of the user messages up to and including that one. Same input, same bytes.
Rejected: *temperature 0 / a fixed seed* still costs a call per step and is not bit-stable on a batching server. *Hashing
the whole conversation* breaks when a client prunes old tool output. *A session id* does not exist in the chat API.
*Appending the block as a trailing message* moves every step, so it can never be cached.

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| Typed round trip drops message-level unknown fields | `Message` has no flatten catcher | `src/api/openai.rs:66`; replay above |
| JSON key order survives a `Value` round trip | `preserve_order` is on | `Cargo.toml`, the `serde_json` entry |
| The body is already re-serialized from a `Value` when not augmented | so an augmented body adds no new formatting change | `src/proxy/handler.rs`, `apply_backend_overrides_bytes` |
| On `/v1/messages`, tool results are `role: "user"` messages | a user message with a `tool_result` block is not a user turn | `src/api/openai.rs:376` block shapes; Anthropic Messages API |
| Gate baseline at `7698113` | 1004 lib tests pass with `influxdb` | gate run 2026-12-23 |

---

## Step-by-Step Tasks

Every task ends with the project gate (RULES Rule A; the working form is in `context/pitfalls.md`, Toolchain).

### T1: Fail open

**File**: `src/proxy/handler.rs`
**What to do**: on `Err` from the side model, WARN and forward the request without a block. Replace the 502 test.
**Verify**: `cargo test --lib augment_backend_failure` → the client gets the main backend's 200 and the original messages reach it.
**Commit**: `[proxy][P6][T1][augment] forward the request when the side model fails`

### T2: Raw-JSON injection for both APIs

**File**: `src/augment.rs`, `src/proxy/handler.rs`
**What to do**: one injection path on `serde_json::Value`, used for OpenAI and Anthropic. Remove the typed shim and
`inject_into_anthropic`. No `stop` rewrite: it only existed to satisfy the typed parse.
**Verify**: handler tests: `reasoning_content`, unknown fields and a string `stop` reach the backend; an Anthropic body with string `content` is injected.
**Commit**: `[proxy][P6][T2][augment] inject into the raw JSON so no request field is lost`

### T3: Once per user message, stable afterwards

**File**: `src/augment.rs`, `src/proxy/handler.rs`
**What to do**: `AugmentBackend` remembers finished blocks (bounded, least recently used out first). Call the side model only when a
user message is the newest thing in the conversation. Put remembered blocks back on all earlier user messages. A failed or
empty answer is remembered as "no block", so a turn never gains one halfway. Two identical requests at once share one call.
**Verify**: handler test replaying two turns against a side model that never repeats itself: 2 calls, every earlier message identical.
**Commit**: `[proxy][P6][T3][augment] ask once per user message and keep earlier blocks in place`

### T4: Counters and docs

**File**: `src/augment.rs`, `src/proxy/handler.rs`, `README.md`, `config.yaml.default`
**What to do**: `llama_proxy_augment_calls_total`, `_failures_total`, `_reused_total` on `/proxy/metrics`; document the behavior.
**Verify**: a test drives each counter by a known amount and reads it from the rendered page.
**Commit**: `[proxy][P6][T4][augment] count side calls, failures and reuse on /proxy/metrics`

### T5: Before/after replay on the built binary

**File**: tracker
**What to do**: the replay above on a binary built after T4, both APIs.
**Expected observation**: *Confirms if* side calls are +1 only on `turn1 step1`, `turn2 step1` and `turn3 step1`, every ratio is `n/n`,
`thinking_kept` equals the number of assistant tool steps, and nothing answers 502. *Refutes if* any of those fails. No noise: it is deterministic.
**Commit**: `[proxy][P6][T5][verify] record the before/after replay`

---

## Critical Files

| File | Change | Priority |
|---|---|---|
| `src/augment.rs` | turns, memory, raw injection, counters | P0 |
| `src/proxy/handler.rs` | call site, metrics page | P0 |
| `README.md`, `config.yaml.default` | behavior | P1 |

---

## Open Questions / Risks

1. **Risk: a proxy restart forgets the blocks**, so running conversations lose them and re-read once. *Mitigation*: accepted;
   mid-turn requests do not call the side model again, so it happens once per conversation. Persisting to disk is possible later.
2. **Risk: a slow side model still delays the first step of each user message** by up to `timeout_secs` (300 in the live run-two config).
   *Mitigation*: it no longer fails the request; the value is the owner's call.
3. **Question: does the added context help at all?** *How we'll settle it*: deferred — needs an A/B, outside a repair plan.

---

## Verification Checklist

- [ ] T1: side model down → client gets the main backend's answer, WARN logged
- [ ] T2: `reasoning_content`, unknown fields, string `stop` arrive unchanged; Anthropic string content is injected
- [ ] T3: two turns, five requests → two side calls, all earlier messages identical
- [ ] T4: three counters render with the right values; README matches
- [ ] T5: replay on the final binary meets the expected observation on both APIs
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: findings harvested into `context/` (Rule D) — bytes on disk, re-read
- [ ] All: plan + tracker `git mv`'d to `completed/`, `SERIES.md` marked done (Rule C)
