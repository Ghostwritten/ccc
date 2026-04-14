use anyhow::{bail, Result};

use crate::config::{load_config, save_config, ApiStyle, ProviderType};

/// `ccc env` — print shell export statements for the active provider.
///
/// This is a convenience alias. The primary workflow is `ccc use <name>`,
/// which persists env vars to `~/.ccc/env` automatically.
///
/// Usage:
///   eval $(ccc env)              # inject current active into this shell
///   eval $(ccc env kubeagent)    # switch + inject into this shell
///   eval $(ccc env --unset)      # unset vars from this shell
pub fn run(name: Option<&str>, shell: &str, unset: bool) -> Result<()> {
    if unset {
        // Only unset shell vars; `ccc use --off` handles the persistent side.
        print_unset_all(shell);
        return Ok(());
    }

    let mut cfg = load_config()?;

    if let Some(target) = name {
        if !cfg.contains(target) {
            bail!(
                "Provider '{}' not found. Run `ccc ls` to see available providers.",
                target
            );
        }
        cfg.active = Some(target.to_string());
        save_config(&cfg)?;
    }

    let active_name = cfg
        .active
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("No active provider. Run `ccc use <name>` first."))?;

    let entry = cfg
        .find(active_name)
        .ok_or_else(|| anyhow::anyhow!("Active provider '{}' not found in config.", active_name))?;

    let lines = build_export_lines(entry, shell)?;
    for line in &lines {
        println!("{}", line);
    }

    Ok(())
}

// ---------------------------------------------------------------------------
// Shared helpers used by both `env` and `use_cmd`
// ---------------------------------------------------------------------------

/// Build the list of shell export/unset lines for a given provider entry.
pub fn build_export_lines(
    entry: &crate::config::ProviderEntry,
    shell: &str,
) -> Result<Vec<String>> {
    let mut lines = Vec::new();

    match entry.provider_type {
        ProviderType::Api => {
            let style = entry.effective_api_style();
            let key = entry.api_key.as_deref().unwrap_or_default();
            let base = entry.base_url.as_deref().unwrap_or_default();

            match style {
                ApiStyle::Anthropic => {
                    // Clear OpenAI vars first to avoid cross-contamination.
                    for k in &["OPENAI_API_KEY", "OPENAI_BASE_URL", "OPENAI_MODEL"] {
                        lines.push(fmt_unset(shell, k));
                    }
                    lines.push(fmt_export(shell, "ANTHROPIC_API_KEY", key));
                    lines.push(fmt_export(
                        shell,
                        "ANTHROPIC_BASE_URL",
                        base.trim_end_matches('/'),
                    ));
                    lines.push(fmt_export(shell, "ANTHROPIC_MODEL", &entry.model));
                }
                ApiStyle::Openai => {
                    for k in &["ANTHROPIC_API_KEY", "ANTHROPIC_BASE_URL", "ANTHROPIC_MODEL"] {
                        lines.push(fmt_unset(shell, k));
                    }
                    let base_trimmed = base.trim_end_matches('/');
                    let url = if base_trimmed.ends_with("/v1") {
                        base_trimmed.to_string()
                    } else {
                        format!("{}/v1", base_trimmed)
                    };
                    lines.push(fmt_export(shell, "OPENAI_API_KEY", key));
                    lines.push(fmt_export(shell, "OPENAI_BASE_URL", &url));
                    lines.push(fmt_export(shell, "OPENAI_MODEL", &entry.model));
                }
            }

            lines.push(fmt_export(shell, "CCC_ACTIVE", &entry.name));
        }
        ProviderType::Session => {
            bail!(
                "Session providers cannot be exported as environment variables.\n\
                 Use `ccc use <api-provider>` to switch to an API provider."
            );
        }
    }

    Ok(lines)
}

/// Build unset lines for all ccc-managed env vars.
pub fn build_unset_lines(shell: &str) -> Vec<String> {
    let keys = [
        "ANTHROPIC_API_KEY",
        "ANTHROPIC_BASE_URL",
        "ANTHROPIC_MODEL",
        "OPENAI_API_KEY",
        "OPENAI_BASE_URL",
        "OPENAI_MODEL",
        "CCC_ACTIVE",
    ];
    keys.iter().map(|k| fmt_unset(shell, k)).collect()
}

fn print_unset_all(shell: &str) {
    for line in build_unset_lines(shell) {
        println!("{}", line);
    }
}

fn fmt_export(shell: &str, key: &str, value: &str) -> String {
    match shell {
        "fish" => format!("set -gx {} \"{}\";", key, value),
        _ => format!("export {}=\"{}\";", key, value),
    }
}

fn fmt_unset(shell: &str, key: &str) -> String {
    match shell {
        "fish" => format!("set -e {};", key),
        _ => format!("unset {};", key),
    }
}
