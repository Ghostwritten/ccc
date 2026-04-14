mod cli;
mod commands;
mod config;
mod errors;
mod providers;

use anyhow::Result;
use clap::Parser;

use cli::{Cli, Commands, ConfigAction};
use commands::add::AddArgs;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Ls => commands::ls::run().await?,

        Commands::Add {
            name,
            model,
            key,
            url,
            style,
            token,
        } => {
            commands::add::run(AddArgs {
                name,
                model,
                api_key: key,
                base_url: url,
                api_style: style,
                session_token: token,
            })?;
        }

        Commands::Use { name, off } => {
            if off {
                commands::use_cmd::run_off()?;
            } else {
                let name = name.ok_or_else(|| {
                    anyhow::anyhow!("Please specify a provider name, or use --off to deactivate.")
                })?;
                commands::use_cmd::run(&name).await?;
            }
        }

        Commands::Check { name } => {
            commands::check::run(name.as_deref()).await?;
        }

        Commands::Rm { name } => {
            commands::rm::run(&name)?;
        }

        Commands::Env { name, shell, unset } => {
            commands::env::run(name.as_deref(), &shell, unset)?;
        }

        Commands::Config { action } => match action {
            ConfigAction::Path => commands::config_cmd::run()?,
        },

        Commands::Version => {
            println!("ccc {}", env!("CARGO_PKG_VERSION"));
        }
    }

    Ok(())
}
