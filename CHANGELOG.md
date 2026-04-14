# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-04-14

### Added

- `ccc add` — import API keys (OpenAI / Anthropic style) and Claude session tokens.
- `ccc use <name>` — switch active provider, persist env vars to `~/.ccc/env`, run health check.
- `ccc use --off` — deactivate current provider and clear environment.
- `ccc ls` — list all providers with concurrent health probes and colored table output.
- `ccc check` — manually test a provider's connectivity.
- `ccc rm` — remove a credential.
- `ccc env` — export active provider as shell environment variables (supports bash/zsh/fish).
- `ccc config path` — display config file location.
- Dual API style support: `openai` (default) and `anthropic`, with style-specific health checks.
- Triple auth headers (Authorization: Bearer, x-api-key, api-key) for maximum provider compatibility.
- Atomic config writes (write to temp file, then rename) to prevent corruption.
- Unix 0600 file permissions on config and env files to protect secrets.
- Shell hook detection with setup guidance on first `ccc use`.
- Cross-style environment cleanup (switching styles automatically unsets the other set of vars).
