# ccc — Cloud-model Command Center

[![CI](https://github.com/Ghostwritten/ccc/actions/workflows/ci.yml/badge.svg)](https://github.com/Ghostwritten/ccc/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A fast, single-binary CLI tool for managing and switching between multiple LLM credentials. Supports OpenAI-compatible and Anthropic-compatible API keys as well as Claude session tokens — switch once, and every new terminal picks up the right environment automatically.

Built with Rust for instant startup and minimal resource footprint.

## Quick Start

```bash
# Build from source
cargo build --release
cp target/release/ccc /usr/local/bin/

# Add a provider (Anthropic-compatible example)
ccc add --name mimo --model mimo-v2-pro \
  --key sk-your-api-key \
  --url https://api.xiaomimimo.com/anthropic \
  --style anthropic

# Activate it
ccc use mimo

# One-time shell setup — new terminals auto-load credentials
echo 'source ~/.ccc/env 2>/dev/null' >> ~/.zshrc

# Open a new terminal, then:
claude   # just works — no login required
```

## Installation

### From Source

Requires Rust 1.70+.

```bash
git clone https://github.com/Ghostwritten/ccc.git
cd ccc
cargo build --release
cp target/release/ccc /usr/local/bin/
```

The release binary is ~3.6 MB (arm64, stripped + LTO).

### Shell Integration

Run this **once** to make provider credentials persist across terminal sessions:

```bash
# Bash / Zsh
echo 'source ~/.ccc/env 2>/dev/null' >> ~/.zshrc

# Fish
echo 'source ~/.ccc/env 2>/dev/null' >> ~/.config/fish/config.fish
```

`ccc use` will remind you about this step if it detects the hook is missing.

## Usage

### Add Credentials

```bash
# OpenAI-compatible API (default style)
ccc add --name openai-prod --model gpt-4o \
  --key sk-xxx --url https://api.openai.com

# Anthropic-compatible API
ccc add --name claude-api --model claude-sonnet-4-20250514 \
  --key sk-xxx --url https://api.anthropic.com \
  --style anthropic

# Claude session token (subscription)
ccc add --name claude-sub --model claude-sonnet-4-20250514 \
  --token your-session-token
```

The `--style` flag controls which health-check strategy and header conventions are used. Defaults to `openai`.

### Switch Context

```bash
ccc use mimo          # switch + write ~/.ccc/env + health check
ccc use openai-prod   # switch to a different provider
ccc use --off         # deactivate — clear credentials from env
```

After `ccc use`, every **new terminal** automatically exports the correct `ANTHROPIC_API_KEY` / `OPENAI_API_KEY` and related variables. No extra commands needed.

### List Providers

```bash
$ ccc ls
╭─────┬────────────┬─────────┬──────────────────────┬─────────┬───────────────╮
│ USE │ NAME       │ TYPE    │ MODEL                │ LATENCY │ STATUS        │
├─────┼────────────┼─────────┼──────────────────────┼─────────┼───────────────┤
│ *   │ mimo       │ API     │ mimo-v2-pro          │ 132ms   │ OK            │
│     │ claude-sub │ Session │ claude-sonnet-4-20250514     │ 224ms   │ Token expired │
╰─────┴────────────┴─────────┴──────────────────────┴─────────┴───────────────╯

  * = current active context
```

Health checks run **concurrently** against all providers. Status labels are context-aware:

| Type    | Healthy       | Unhealthy (401/403)  |
|---------|---------------|----------------------|
| API     | `OK`          | `Invalid key`        |
| Session | `Token valid` | `Token expired`      |

### Other Commands

```bash
ccc check              # health-check the active provider
ccc check mimo         # health-check a specific provider
ccc rm old-provider    # remove a credential
ccc config path        # show config file location (~/.ccc/config.toml)
ccc version            # print version
```

### Environment Export (Advanced)

For the **current** terminal session (without opening a new one):

```bash
eval $(ccc env)              # export current active provider
eval $(ccc env mimo)         # switch + export in one shot
eval $(ccc env --unset)      # unset all ccc-managed env vars
eval $(ccc env --shell fish) # Fish syntax
```

Most users won't need `ccc env` — the shell hook set up during installation handles this automatically.

## Environment Variables

`ccc use` manages these variables depending on the provider's API style:

**Anthropic style:**

| Variable             | Example                                   |
|----------------------|-------------------------------------------|
| `ANTHROPIC_API_KEY`  | `sk-your-key`                             |
| `ANTHROPIC_BASE_URL` | `https://api.anthropic.com`               |
| `ANTHROPIC_MODEL`    | `claude-sonnet-4-20250514`                        |

**OpenAI style:**

| Variable            | Example                          |
|---------------------|----------------------------------|
| `OPENAI_API_KEY`    | `sk-your-key`                    |
| `OPENAI_BASE_URL`   | `https://api.openai.com/v1`      |
| `OPENAI_MODEL`      | `gpt-4o`                         |

`CCC_ACTIVE` is always set to the active provider name. When switching styles, the other set of variables is automatically unset to prevent cross-contamination.

## Configuration

All state is stored in `~/.ccc/`:

```
~/.ccc/
├── config.toml   # provider registry + active pointer (0600)
└── env            # shell-sourceable env exports (0600)
```

Both files are created with `0600` permissions to protect API keys. Config writes are atomic (write to temp file, then rename) to prevent corruption.

Example `config.toml`:

```toml
active = "mimo"

[[providers]]
name = "mimo"
type = "api"
model = "mimo-v2-pro"
api_key = "sk-xxx"
base_url = "https://api.xiaomimimo.com/anthropic"
api_style = "anthropic"

[[providers]]
name = "openai-prod"
type = "api"
model = "gpt-4o"
api_key = "sk-xxx"
base_url = "https://api.openai.com"
```

## Architecture

```
src/
├── main.rs              # Entrypoint — tokio async + clap dispatch
├── cli.rs               # Command definitions (clap derive)
├── config.rs            # TOML persistence, atomic writes, 0600 perms
├── errors.rs            # Error types (thiserror)
├── providers/
│   ├── mod.rs           # ModelProvider trait + factory
│   ├── api.rs           # OpenAI / Anthropic health probes
│   └── session.rs       # Claude session token validation
└── commands/
    ├── ls.rs            # Concurrent health probes + tabled output
    ├── add.rs           # Credential import (API / Session)
    ├── use_cmd.rs       # Context switch + env persistence
    ├── rm.rs            # Credential removal
    ├── check.rs         # Manual health probe
    ├── env.rs           # Shell export generation
    └── config_cmd.rs    # Config path display
```

Key design decisions:

- **Trait-based providers** — `ModelProvider` trait abstracts health-check behavior; adding a new provider type means implementing one struct.
- **Concurrent probes** — `ccc ls` spawns all health checks via `tokio::spawn`, bounded by a 10s per-provider timeout.
- **Triple auth headers** — API health checks send `Authorization: Bearer`, `x-api-key`, and `api-key` simultaneously to maximize compatibility across providers and proxies.
- **Anthropic 400 = healthy** — For Anthropic-style probes, a `400 Bad Request` (from the intentionally empty `messages` array) confirms the endpoint is alive and auth passed.

## Compatibility

Tested providers:

| Provider       | Style       | Base URL                                    |
|----------------|-------------|---------------------------------------------|
| OpenAI         | `openai`    | `https://api.openai.com`                    |
| Anthropic      | `anthropic` | `https://api.anthropic.com`                 |
| DeepSeek       | `openai`    | `https://api.deepseek.com`                  |
| Xiaomi MiMo    | `anthropic` | `https://api.xiaomimimo.com/anthropic`      |
| Xiaomi MiMo    | `openai`    | `https://api.xiaomimimo.com`                |
| Any OpenAI-compatible proxy | `openai` | Custom URL                         |

## License

MIT
