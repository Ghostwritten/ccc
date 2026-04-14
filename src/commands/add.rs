use anyhow::{bail, Result};
use colored::Colorize;

use crate::config::{load_config, save_config, ApiStyle, ProviderEntry, ProviderType};

/// Arguments parsed from the CLI for the `add` subcommand.
pub struct AddArgs {
    pub name: String,
    pub model: String,
    pub api_key: Option<String>,
    pub base_url: Option<String>,
    pub api_style: String,
    pub session_token: Option<String>,
}

/// `ccc add` — import a new credential.
pub fn run(args: AddArgs) -> Result<()> {
    let mut cfg = load_config()?;

    // Guard: duplicate names.
    if cfg.contains(&args.name) {
        bail!(
            "Provider '{}' already exists. Remove it first with `ccc rm {}`.",
            args.name,
            args.name
        );
    }

    // Parse API style.
    let style: ApiStyle = args
        .api_style
        .parse()
        .map_err(|e: String| anyhow::anyhow!(e))?;

    // Determine provider type from the supplied flags.
    let entry = if let Some(token) = args.session_token {
        if args.api_key.is_some() || args.base_url.is_some() {
            bail!("Cannot mix --token with --key / --url. Choose one mode.");
        }
        ProviderEntry {
            name: args.name.clone(),
            provider_type: ProviderType::Session,
            model: args.model,
            api_key: None,
            base_url: None,
            api_style: None,
            session_token: Some(token),
        }
    } else if let Some(key) = args.api_key {
        let url = args
            .base_url
            .unwrap_or_else(|| "https://api.openai.com".into());

        // Store api_style only when it's non-default (anthropic), to keep
        // the config file clean for the common case.
        let stored_style = if style == ApiStyle::Openai {
            None
        } else {
            Some(style)
        };

        ProviderEntry {
            name: args.name.clone(),
            provider_type: ProviderType::Api,
            model: args.model,
            api_key: Some(key),
            base_url: Some(url),
            api_style: stored_style,
            session_token: None,
        }
    } else {
        bail!("Please provide either --key (API mode) or --token (Session mode).");
    };

    cfg.providers.push(entry);

    // Auto-activate if this is the first provider.
    if cfg.providers.len() == 1 {
        cfg.active = Some(args.name.clone());
    }

    save_config(&cfg)?;
    println!(
        "{} Provider '{}' added successfully.",
        "✓".green().bold(),
        args.name.cyan()
    );

    Ok(())
}
