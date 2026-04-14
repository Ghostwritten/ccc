use anyhow::{bail, Result};
use colored::Colorize;

use crate::config::{load_config, save_config};

/// `ccc rm <name>` — remove a credential.
pub fn run(name: &str) -> Result<()> {
    let mut cfg = load_config()?;

    if !cfg.remove(name) {
        bail!(
            "Provider '{}' not found. Run `ccc ls` to see available providers.",
            name
        );
    }

    save_config(&cfg)?;
    println!("{} Provider '{}' removed.", "✓".green().bold(), name.cyan());

    Ok(())
}
