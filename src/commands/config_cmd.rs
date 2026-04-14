use anyhow::Result;
use colored::Colorize;

use crate::config::config_path;

/// `ccc config path` — print the configuration file location.
pub fn run() -> Result<()> {
    let p = config_path()?;
    println!("{}", p.display().to_string().cyan());
    Ok(())
}
