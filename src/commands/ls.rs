use anyhow::Result;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};
use tabled::settings::Style;
use tabled::{Table, Tabled};

use crate::config::{load_config, ProviderType};
use crate::providers::build_provider;

#[derive(Tabled)]
struct Row {
    #[tabled(rename = "USE")]
    active: String,
    #[tabled(rename = "NAME")]
    name: String,
    #[tabled(rename = "TYPE")]
    kind: String,
    #[tabled(rename = "MODEL")]
    model: String,
    #[tabled(rename = "LATENCY")]
    latency: String,
    #[tabled(rename = "STATUS")]
    status: String,
}

/// Map a raw health-check result into a human-friendly status label.
///
/// STATUS purely reflects **credential validity**, not usage state.
/// The `USE` column (`*`) is the sole indicator of what is active.
fn format_status(reachable: bool, message: &str, provider_type: &ProviderType) -> String {
    if reachable {
        match provider_type {
            ProviderType::Api => "OK".green().to_string(),
            ProviderType::Session => "Token valid".green().to_string(),
        }
    } else {
        let label = match provider_type {
            ProviderType::Session => {
                if message.contains("401") || message.contains("403") {
                    "Token expired"
                } else {
                    message
                }
            }
            ProviderType::Api => {
                if message.contains("401") {
                    "Invalid key"
                } else {
                    message
                }
            }
        };
        label.red().to_string()
    }
}

/// `ccc ls` — list all providers with concurrent health probes.
pub async fn run() -> Result<()> {
    let cfg = load_config()?;

    if cfg.providers.is_empty() {
        println!(
            "{}",
            "No providers configured. Run `ccc add` to get started.".dimmed()
        );
        return Ok(());
    }

    // Show a spinner while probes are in-flight.
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::default_spinner()
            .template("{spinner:.cyan} {msg}")
            .expect("invalid template"),
    );
    pb.set_message("Probing providers...");
    pb.enable_steady_tick(std::time::Duration::from_millis(80));

    // Spawn concurrent health checks.
    let mut handles = Vec::with_capacity(cfg.providers.len());
    for entry in &cfg.providers {
        let provider = build_provider(entry);
        let name = entry.name.clone();
        let kind = entry.provider_type.clone();
        let model = entry.model.clone();
        let is_active = cfg.active.as_deref() == Some(entry.name.as_str());

        handles.push(tokio::spawn(async move {
            let hs = provider.check_health().await;
            (name, kind, model, is_active, hs)
        }));
    }

    // Collect results.
    let mut rows = Vec::with_capacity(handles.len());
    for h in handles {
        let (name, kind, model, is_active, hs) = h.await?;
        rows.push(Row {
            active: if is_active {
                "*".green().bold().to_string()
            } else {
                " ".into()
            },
            name,
            kind: kind.to_string(),
            model,
            latency: format!("{:.0?}", hs.latency),
            status: format_status(hs.reachable, &hs.message, &kind),
        });
    }

    pb.finish_and_clear();

    let table = Table::new(&rows).with(Style::rounded()).to_string();
    println!("{table}");

    // Legend
    println!("\n  {} = current active context", "*".green().bold());

    Ok(())
}
