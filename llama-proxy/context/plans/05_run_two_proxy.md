<!-- hands-plan:v1 2026-10-16 -->
# Plan 05 — `just run-two`: one proxy, two backends

> **Status**: in-progress
> **Created**: 2026-12-19
> **Depends on**: N/A (backends: `server/basalt/run-two`, basalt Plan 35)
> **Goal**: `just run-two` serves Muse (`:8700`) by default and Qwen4 (`:8710`) for neckbeard, hoodie and light, while `just runstream` keeps sending everything to `:8700` with no agent edits.
> **Agent**: implementation agent

> **Before writing any code, re-read `context/plans/RULES.md` in full.**
> For historical context, completed plans live in `context/plans/completed/`.

---

## TL;DR

**What**: A second proxy config with two backend groups, a recipe that runs it, and one model alias (`cosmo-alt`) the two reviewer agents ask for.

**Deliverables**:
1. `config.run-two.yaml.default` (tracked) and the owner's live `config.run-two.yaml` (gitignored)
2. `just run-two`
3. `cosmo-alt` in `opencode.jsonc`, with neckbeard and hoodie pinned to `cosmo-proxy/cosmo-alt#high`
4. Both READMEs

**Estimated effort**: Small (2 h)

---

## Scope

**In**: `llama-proxy/` config, justfile and docs; root `.gitignore` and `README.md`; `opencode/container_data/config/opencode/` (one model line, two `model:` pins).
**Out**: Rust code, `server/basalt/`, `opencode-legacy/`. If a fix needs to cross this line, **stop** and record the blocker in the tracker.

---

## Context

Owner request, 2026-12-19, after `server/basalt/run-two` put two servers on one card. The owner does not want to
keep switching the agents' `.md` files between one-backend and two-backend runs.

### Pre-Identified Bug/Issue

A feature. Today there is no recipe and no config for two backends:

```bash
$ git show 43c51b8:llama-proxy/justfile | grep -cE '^run-two:'
0
$ git grep -c 'cosmo-alt' 43c51b8 -- . ; echo "rc $?"
rc 1
```

### Why an alias resolved by the proxy config

The agents name an alias and the running config decides where it goes. In single-backend mode the node's
`model:` rewrites every requested name, so the alias lands on `:8700` without a second set of agent files.
Rejected: pinning the agents to a direct `:8710` provider (breaks plain `runstream`), and a second `alt`
node on Muse as a fallback (`priority_free` would send one of two parallel reviewers to Muse whenever
Qwen4 is busy, not only when it is down).

### Key Facts

| Fact | Value | How confirmed |
|---|---|---|
| A group with `mappings: []` is the catch-all | unmatched and model-less requests go there | `src/backends/grouped.rs` `find_group` |
| A node's `model:` rewrites the request's model | every name becomes the node's | `src/proxy/handler.rs:1450` |
| The proxy does not act on `reasoning_effort` | passed through in the JSON body | grep of `src/` finds only the type in `src/api/openai.rs` and tests; live check in T5 |
| Both servers accept effort `high`, default `xhigh` | Muse also `medium` | `curl :8700/v1/models`, `curl :8710/v1/models`, 2026-12-19 |
| Backend model names | `cosmo-6000`, `cosmo-6000-qwen4` | same |
| Reviewers run at `high` on purpose | `#high` needs the variant declared on the target model | commit `a2781da` |

---

## Step-by-Step Tasks

The project gate (RULES.md Rule A) follows every **Verify** below.

### T1: The two-backend config

**File**: `config.run-two.yaml.default`, root `.gitignore`, live `config.run-two.yaml` (not committed)

**What to do**: Groups `main` (catch-all, `:8700`, `cosmo-6000`) and `alt` (`cosmo-alt`, `cosmo-light`, `cosmo-6000-qwen4`, the haiku names; `:8710`, `cosmo-6000-qwen4`), both `timeout_seconds: 1200`, no temperature or reasoning keys. Ignore the live file **before** creating it: it carries the InfluxDB token.

**Verify**: `check-config` and `test-backend` on both files → both groups listed, both backends reachable; `git check-ignore config.run-two.yaml` → matched.

**Commit**: `[proxy][P5][T1][config] add the two-backend run-two config`

### T2: The recipe

**File**: `justfile`, `README.md`

**What to do**: `run-two` = `runstream` plus `--config config.run-two.yaml`. Document it and the alias table.

**Verify**: `just --dry-run run-two` → the `runstream` command with the config added; `runstream` unchanged.

**Commit**: `[proxy][P5][T2][just] add just run-two`

### T3: The `cosmo-alt` model

**File**: `opencode/container_data/config/opencode/opencode.jsonc`

**What to do**: One line, a copy of the `cosmo-proxy` model's (limits, capabilities, `high` variant). `cosmo-light` stays as it is.

**Verify**: `bin/model-switcher status` → lists `cosmo-proxy/cosmo-alt` with the same limits as `cosmo-proxy/cosmo-proxy`.

**Commit**: `[proxy][P5][T3][opencode] declare the cosmo-alt model`

### T4: Pin the reviewers

**File**: `agents/neckbeard.md`, `agents/hoodie.md`, root `README.md`

**What to do**: `cosmo-proxy/cosmo-proxy#high` → `cosmo-proxy/cosmo-alt#high`. Nothing else in the files changes.

**Verify**: `bin/model-switcher status` → both reviewers on `cosmo-alt#high`, `local-mind` and `chat` on `cosmo-proxy`.

**Commit**: `[proxy][P5][T4][agents] pin neckbeard and hoodie to cosmo-alt`

### T5: Live routing and reasoning check

**File**: tracker only

**What to do**: On a spare port with no exporter, run the proxy once per config against the live servers, and once against a capture server.

**Expected observation**:
- **Confirms if**: `cosmo-proxy` / `cosmo-alt` / `cosmo-light` reach 8700/8710/8710 under run-two and 8700 three times under the single-backend config, streaming and not; `reasoning_effort: high` arrives unchanged and is not added when absent.
- **Refutes if**: any request reaches another backend, or any reasoning field differs from what was sent.

**Commit**: `[proxy][P5][T5][verify] record the run-two routing and reasoning checks`

---

## Critical Files

| File | Change | Priority |
|---|---|---|
| `config.run-two.yaml.default` | new, two groups | P0 |
| `justfile` | `run-two` recipe | P0 |
| `opencode/container_data/config/opencode/opencode.jsonc` | `cosmo-alt` model | P0 |
| `opencode/container_data/config/opencode/agents/{neckbeard,hoodie}.md` | model pin | P0 |
| `README.md` (both) | docs | P1 |

---

## Open Questions / Risks

1. **Risk: Qwen4 is down under `run-two`.** Reviews fail instead of moving to Muse. *Mitigation*: documented; run `just runstream` instead.
2. **Risk: both recipes use `:8799`.** *Mitigation*: documented; one at a time.
3. **Risk: `model-switcher all` overwrites the two pins.** *Mitigation*: documented.
4. **Question: does a real review in opencode behave as expected?** *How we'll settle it*: the owner restarts the proxy and opencode and runs one.

---

## Verification Checklist

- [x] T1: `check-config` and `test-backend` pass on both files; the live file is ignored by git
- [x] T2: `just --dry-run run-two` prints the `runstream` command plus the config
- [x] T3: `model-switcher status` lists `cosmo-alt` with `cosmo-proxy`'s limits
- [x] T4: `model-switcher status` shows both reviewers on `cosmo-alt#high`, the primaries unchanged
- [ ] T5: the routing matrix and the reasoning capture match the expected observation
- [ ] Owner: one real review through `just run-two`
- [ ] All: the project gate (Rule A) passes on the final commit
- [ ] All: findings harvested into `context/` (Rule D)
- [ ] All: plan + tracker moved to `completed/`, `SERIES.md` marked done (Rule C)
