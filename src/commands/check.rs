use anyhow::{bail, Result};
use colored::Colorize;

use crate::config::load_config;
use crate::providers::build_provider;

/// `ccc check [name]` — manually test a provider's health.
///
/// If no name is given, tests the currently active provider.
pub async fn run(name: Option<&str>) -> Result<()> {
    let cfg = load_config()?;

    let target = match name {
        Some(n) => n.to_string(),
        None => cfg.active.clone().ok_or_else(|| {
            anyhow::anyhow!("No active provider. Specify a name or run `ccc use`.")
        })?,
    };

    let entry = cfg
        .find(&target)
        .ok_or_else(|| anyhow::anyhow!("Provider '{}' not found.", target))?;

    let provider = build_provider(entry);
    print!("Checking '{}' ({})... ", target.cyan(), entry.provider_type);
    let hs = provider.check_health().await;

    if hs.reachable {
        println!("{} ({:.0?})", "OK".green().bold(), hs.latency);
    } else {
        println!(
            "{}: {} ({:.0?})",
            "FAIL".red().bold(),
            hs.message,
            hs.latency
        );
        bail!("Health check failed.");
    }

    Ok(())
}
