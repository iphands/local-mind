# local-mind

A containerized multi-agent AI development environment that enforces mandatory peer review for all code changes.
Uses local LLMs built on [OpenCode](https://opencode.ai) and [oh-my-opencode](https://github.com/travisennis/oh-my-opencode).

## Overview

local-mind implements a three-agent architecture where no code can be written without parallel approval from two reviewer agents:

| Agent | Role | Focus |
|-------|------|-------|
| **local-mind** | Primary developer | Proposes code, coordinates reviews, writes files |
| **neckbeard** | Senior reviewer | Bugs, security, code quality, pattern consistency |
| **hoodie** | Junior reviewer | Performance, usability, UX, creative suggestions |

Reviewers have read-only access (grep, glob, read) and cannot modify files. The primary agent is forbidden from writing code without sign-off from both reviewers.

## Architecture

```
┌─────────────────────────────────────────────┐
│  Docker Container (Fedora)                  │
│                                             │
│  ┌───────────┐   ┌──────────┐               │
│  │local-mind │──>│neckbeard │ (parallel)    │
│  │ (primary) │──>│  hoodie  │               │
│  └─────┬─────┘   └──────────┘               │
│        │ write only after both approve      │
│        v                                    │
│   [codebase]                                │
│                                             │
│  OpenCode + oh-my-opencode                  │
└──────────────┬──────────────────────────────┘
               │ OpenAI-compatible API
               v
┌──────────────────────────────────────────────┐
│  llama-proxy (cosmo.lan:8799)                │
│  Rust reverse proxy with response fixing,    │
│  metrics, and multi-backend load balancing   │
└──────────────┬───────────────────────────────┘
               │
               v
┌──────────────────────────────────────────────┐
│  Local LLM Servers (cosmo.lan)               │
│  ┌────────────┐  ┌────────────┐              │
│  │ cosmo-6000 │  │ cosmo-4060 │              │
│  │ :8700      │  │ :8701      │              │
│  └────────────┘  └────────────┘              │
│  ikllama / llama.cpp + CUDA                  │
└──────────────────────────────────────────────┘
```

## Project Structure

```
.
├── bin/                        # Entry point scripts
│   ├── opencode                # Launch the OpenCode 2 dev container (default, :8082; ad-hoc :8880-8889)
│   ├── opencode-legacy         # Launch the legacy OpenCode 1 + oh-my-opencode container (:8080)
│   ├── build-container-opencode-base  # Shared base image (ocli-base)
│   ├── build-container-opencode
│   ├── build-container-opencode-legacy
│   ├── model-holder            # Lock model files in memory
│   ├── model-switcher          # Switch default/agent models, context size, image input (opencode 2)
│   ├── ocm                     # OpenCode model management
│   └── count-subagent-calls    # Count subagent usage
│
├── llama-proxy/                # Rust HTTP reverse proxy
│   ├── src/                    # Proxy source code
│   ├── config.yaml.default     # Config template
│   └── README.md               # Full proxy documentation
│
├── opencode/                   # Main dev environment (OpenCode 2, no omo/ocmonitor)
│   ├── Dockerfile.base         # Fedora-based shared base (ocli-base)
│   ├── .dnf-deps               # Fedora packages for the base
│   ├── Dockerfile              # OpenCode 2 on ocli-base (ocli)
│   ├── bin/                    # In-container ~/bin: opencode joins the serve, opencode-serve runs it
│   ├── helpers/
│   │   └── model-switcher/     # Rust: model/context/image switcher for opencode.jsonc + agents/*.md
│   └── container_data/
│       └── config/opencode/
│           ├── opencode.jsonc  # Provider & permission config
│           └── agents/         # Agent definitions (chat, local-mind, neckbeard, hoodie)
│
├── opencode-legacy/            # Legacy OpenCode 1 + oh-my-opencode environment
│   ├── Dockerfile              # OpenCode 1 + oh-my-opencode + ocmonitor on ocli-base (ocli-legacy)
│   ├── container_data/
│   │   └── config/opencode/
│   │       ├── opencode.jsonc  # Provider & permission config
│   │       ├── oh-my-opencode.json
│   │       └── agent/          # Agent definitions
│   │           ├── local-mind.md
│   │           ├── neckbeard.md
│   │           └── hoodie.md
│   ├── vendor/                 # Read-only reference: OpenCode & oh-my-opencode source
│   └── plans/                  # Planning documents
│
├── model-holder/               # Rust: mmap + mlock model files to prevent cache thrashing
│
└── server/
    ├── proxy -> ../llama-proxy  # Symlink to llama-proxy
    ├── llamacpp/                # llama.cpp LLM server infrastructure
    │   ├── Dockerfile           # CUDA build
    │   ├── run-6000             # Start cosmo-6000 server (:8700, RTX 3070)
    │   ├── run-4060             # Start cosmo-4060 server (:8701, RTX 4060)
    │   ├── run-both             # Start with both GPUs
    │   ├── run-common           # Shared startup logic
    │   └── vendor/              # llama.cpp source
    ├── ikllama/                 # ik_llama.cpp server (alternative backend)
    │   ├── Dockerfile
    │   ├── run-6000
    │   ├── run-4060
    │   └── vendor/
    ├── vllm/                    # vLLM server infrastructure
    ├── sglang/                  # SGLang server infrastructure
    └── trtllm/                  # TensorRT-LLM infrastructure
```

## Prerequisites

- Docker
- NVIDIA GPU(s) with CUDA 12.4+ (for LLM servers)
- Network access to LLM server hosts (or run locally)

## Quick Start

### 1. Build and Start LLM Servers

```bash
cd server/llamacpp       # or server/ikllama
./run-both               # Starts cosmo-6000 on :8700, cosmo-4060 on :8701
```

Or individually:

```bash
./run-6000               # RTX 3070 (GPU 0) - port 8700
./run-4060               # RTX 4060 - port 8701
```

### 2. Start llama-proxy

```bash
cd llama-proxy
cp config.yaml.default config.yaml
# Edit config.yaml to set backend URL(s)
cargo run --release -- run --config config.yaml
```

The proxy listens on `:8799` by default and routes to the backend LLM servers.

With two servers up (`server/basalt/run-two`), `just run-two` in `llama-proxy/` serves both: `neckbeard` and
`hoodie` ask for `cosmo-alt`, which goes to `:8710`, and everything else goes to `:8700`. `just runstream` sends
all of it to `:8700`, so the agent files stay the same either way. `bin/model-switcher all` would overwrite those
two pins.

### 3. Launch the Dev Container

```bash
bin/opencode
```

This builds the Docker image (if needed) and drops you into a Fedora container with OpenCode 2 and all development tools pre-installed. The legacy OpenCode 1 + oh-my-opencode container is still available as `bin/opencode-legacy`. Your `~/prog` directory is mounted read-write.

### 4. Start OpenCode Inside the Container

```bash
opencode
```

The `local-mind` agent is configured as the default. It will automatically coordinate with `neckbeard` and `hoodie` for all code changes.

### Blender

OpenCode starts a headless Blender for each project directory, through the
[Blender Lab MCP server](https://projects.blender.org/lab/blender_mcp). Ask `local-mind` to model,
run Blender Python, or render; files land wherever you tell it.

- Check it with `opencode mcp list`. Reconnect or disconnect it from `/mcps`. Logs are in `/tmp/blender-mcp/`.
- There is no window, so the screenshot tools fail. Have the agent render a PNG and read that.
- Cycles renders on the CPU; the launcher hides the CUDA devices, which the model servers use.
- The scene lives in memory until it is saved to a `.blend`.

## LLM Providers

All providers use OpenAI-compatible APIs:

| Provider | Endpoint | GPU | Notes |
|----------|----------|-----|-------|
| cosmo-00 | `http://cosmo.lan:8700/v1` | RTX 3070 | Direct backend |
| cosmo-01 | `http://cosmo.lan:8701/v1` | RTX 4060 | Direct backend |
| cosmo-proxy | `http://cosmo.lan:8799/v1` | Load-balanced | Via llama-proxy |
| runpod | RunPod proxy URL | Cloud | Remote fallback |

## llama-proxy

The `llama-proxy/` directory contains a Rust reverse proxy that sits between OpenCode and the LLM backends. Features:

- **Response fixing**: Repairs malformed tool calls and JSON from LLM outputs
- **Multi-backend routing**: Route requests to different backends by model name
- **Load balancing**: `round_robin` or `priority_free` strategies
- **Metrics**: Tokens/sec, context usage, request timing
- **InfluxDB export**: Remote telemetry for monitoring

See `llama-proxy/README.md` for full documentation.

## Helper Tools

### model-switcher

Switches models and model size info in the OpenCode 2 config
(`opencode/container_data/config/opencode/`). `bin/model-switcher` builds it and runs it from
`opencode/`, so it works from any directory:

```bash
bin/model-switcher                      # TUI: system default, then each agent's model
bin/model-switcher all                  # TUI: default + every agent to one model
bin/model-switcher status               # Default/agent models + each model's limits and image input
bin/model-switcher ctx 262144 balanced  # limit.context + limit.input (safe 76% / balanced 85% / aggressive 92%)
bin/model-switcher ctx off              # Drop limit.input
bin/model-switcher image on|off         # "image" in each model's capabilities.input
```

Restart the opencode container (or serve) to pick up changes. The oh-my-openagent commands
(`omo`, `vision`, `restore-omo-defaults`) are gone with the legacy setup.

### model-holder

Locks model files into memory via mmap to prevent cache thrashing during inference:

```bash
bin/model-holder tui "/path/to/models/*.gguf"
```

Files are pinned one at a time by default — the right choice for a NAS, where
concurrent `mlock()` calls compete for the same link. For models on local NVMe,
`--lock-threads 8` pins the set faster. `oneshot` runs the same load-and-lock
pass but then exits, which drops the pin: use it to prewarm the page cache from
a boot or pre-start script, and `tui` when the pages have to survive until
llama.cpp restarts. `check` is a read-only diff of which model files the holder
and the llama.cpp processes each have mapped.

## Review Workflow

The enforced workflow for every code change:

1. **Draft** - `local-mind` proposes code (does not write to disk)
2. **Review** - Both `neckbeard` and `hoodie` are called in parallel via `task` tool
3. **Summarize** - `local-mind` presents reviewer feedback to the user
4. **Write** - Only after both reviewers respond, code is written to disk

Reviews are also mandatory after running commands to verify changes -- `local-mind` cannot declare success without reviewer confirmation of the output.

## Tech Stack

- **Container**: Fedora with development tools, PHP/Composer, Node.js/Bun, Rust
- **AI Framework**: OpenCode + oh-my-opencode plugin system
- **LLM Inference**: ikllama/llama.cpp, vLLM, SGLang, or TensorRT-LLM with CUDA GPU acceleration
- **Proxy**: llama-proxy (Rust) with response fixing, load balancing, and metrics
- **Helper Tools**: Rust (clap, crossterm, memmap2, serde)
- **Agent Definitions**: Markdown with YAML frontmatter
