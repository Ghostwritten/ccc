use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "ccc",
    about = "Cloud-model Command Center — manage and switch LLM credentials",
    version,
    propagate_version = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// List all credentials with concurrent connectivity probes
    #[command(alias = "list")]
    Ls,

    /// Import a new credential (API or Session mode)
    Add {
        /// Human-readable alias for this provider
        #[arg(long)]
        name: String,

        /// Model identifier (e.g. gpt-4o, claude-sonnet-4-20250514, deepseek-chat)
        #[arg(long)]
        model: String,

        /// API key (for API mode)
        #[arg(long, alias = "key")]
        key: Option<String>,

        /// Base URL of the API endpoint (for API mode, default: https://api.openai.com)
        #[arg(long, alias = "url")]
        url: Option<String>,

        /// API style: openai (default) or anthropic — controls health-check and header conventions
        #[arg(long, default_value = "openai")]
        style: String,

        /// Session token (for Session mode)
        #[arg(long, alias = "token")]
        token: Option<String>,
    },

    /// Switch the active model context and persist environment variables
    ///
    /// After switching, new terminals will auto-load the provider's env vars.
    #[command(alias = "switch")]
    Use {
        /// Name of the provider to activate (omit with --off to deactivate)
        name: Option<String>,

        /// Deactivate current provider and clear environment
        #[arg(long)]
        off: bool,
    },

    /// Manually test a provider's connectivity
    Check {
        /// Provider name (defaults to the active one)
        name: Option<String>,
    },

    /// Remove a credential
    Rm {
        /// Name of the provider to remove
        name: String,
    },

    /// Export active provider as shell environment variables
    ///
    /// Usage:
    ///   eval $(ccc env kubeagent)   # switch + inject
    ///   eval $(ccc env)             # inject current active
    ///   eval $(ccc env --unset)     # deactivate + clean up
    Env {
        /// Provider to switch to before exporting (optional)
        name: Option<String>,

        /// Shell syntax: bash/zsh (default) or fish
        #[arg(long, default_value = "bash")]
        shell: String,

        /// Deactivate: clear active provider and unset all env vars
        #[arg(long)]
        unset: bool,
    },

    /// Configuration utilities
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// Print version information
    Version,
}

#[derive(Subcommand)]
pub enum ConfigAction {
    /// Show the configuration file path
    Path,
}
