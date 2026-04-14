use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::errors::CccError;

/// Top-level configuration structure, maps directly to `~/.ccc/config.toml`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AppConfig {
    /// Name of the currently active provider (if any).
    #[serde(default)]
    pub active: Option<String>,

    /// All registered credential providers.
    #[serde(default)]
    pub providers: Vec<ProviderEntry>,
}

/// A single credential entry stored in the config file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderEntry {
    /// User-defined alias for this provider (must be unique).
    pub name: String,

    /// Provider kind: "api" or "session".
    #[serde(rename = "type")]
    pub provider_type: ProviderType,

    /// Model identifier (e.g. "gpt-4o", "claude-sonnet-4-20250514", "deepseek-chat").
    pub model: String,

    // --- API-mode fields ---
    /// API key (only for `api` type).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_key: Option<String>,

    /// Base URL of the API endpoint (only for `api` type).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,

    /// API style: "openai" (default) or "anthropic".
    /// Determines the health-check strategy and header conventions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_style: Option<ApiStyle>,

    // --- Session-mode fields ---
    /// Session token (only for `session` type).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProviderType {
    Api,
    Session,
}

impl std::fmt::Display for ProviderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProviderType::Api => write!(f, "API"),
            ProviderType::Session => write!(f, "Session"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ApiStyle {
    Openai,
    Anthropic,
}

impl Default for ApiStyle {
    fn default() -> Self {
        Self::Openai
    }
}

impl std::fmt::Display for ApiStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ApiStyle::Openai => write!(f, "openai"),
            ApiStyle::Anthropic => write!(f, "anthropic"),
        }
    }
}

impl std::str::FromStr for ApiStyle {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "openai" => Ok(Self::Openai),
            "anthropic" => Ok(Self::Anthropic),
            other => Err(format!(
                "Unknown API style: '{}'. Use 'openai' or 'anthropic'.",
                other
            )),
        }
    }
}

impl ProviderEntry {
    /// Resolve the effective API style (defaults to OpenAI).
    pub fn effective_api_style(&self) -> ApiStyle {
        self.api_style.clone().unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// Path helpers
// ---------------------------------------------------------------------------

/// Returns `~/.ccc/`.
pub fn config_dir() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Cannot determine home directory")?;
    Ok(home.join(".ccc"))
}

/// Returns `~/.ccc/config.toml`.
pub fn config_path() -> Result<PathBuf> {
    Ok(config_dir()?.join("config.toml"))
}

// ---------------------------------------------------------------------------
// Read / Write
// ---------------------------------------------------------------------------

/// Load config from disk. Returns a default (empty) config if the file does
/// not exist yet.
pub fn load_config() -> Result<AppConfig> {
    let path = config_path()?;
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let raw =
        fs::read_to_string(&path).with_context(|| format!("Failed to read {}", path.display()))?;
    let cfg: AppConfig = toml::from_str(&raw).map_err(CccError::TomlDe)?;
    Ok(cfg)
}

/// Persist config to disk **atomically**: write to a temporary file first,
/// then rename. Also enforces Unix permission `0600`.
pub fn save_config(cfg: &AppConfig) -> Result<()> {
    let dir = config_dir()?;
    fs::create_dir_all(&dir)
        .with_context(|| format!("Failed to create config dir {}", dir.display()))?;

    let path = config_path()?;
    let tmp_path = path.with_extension("toml.tmp");

    let content = toml::to_string_pretty(cfg).map_err(CccError::TomlSer)?;
    fs::write(&tmp_path, &content)
        .with_context(|| format!("Failed to write temp config {}", tmp_path.display()))?;

    // Enforce 0600 on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600))?;
    }

    fs::rename(&tmp_path, &path).with_context(|| {
        format!(
            "Failed to rename {} -> {}",
            tmp_path.display(),
            path.display()
        )
    })?;

    Ok(())
}

// ---------------------------------------------------------------------------
// Convenience helpers
// ---------------------------------------------------------------------------

impl AppConfig {
    /// Find a provider by name.
    pub fn find(&self, name: &str) -> Option<&ProviderEntry> {
        self.providers.iter().find(|p| p.name == name)
    }

    /// Find a provider mutably.
    #[allow(dead_code)]
    pub fn find_mut(&mut self, name: &str) -> Option<&mut ProviderEntry> {
        self.providers.iter_mut().find(|p| p.name == name)
    }

    /// Remove a provider by name. Returns `true` if it was found.
    pub fn remove(&mut self, name: &str) -> bool {
        let before = self.providers.len();
        self.providers.retain(|p| p.name != name);
        // If we removed the active provider, clear the pointer.
        if self.active.as_deref() == Some(name) {
            self.active = None;
        }
        self.providers.len() < before
    }

    /// Check whether a name is already taken.
    pub fn contains(&self, name: &str) -> bool {
        self.providers.iter().any(|p| p.name == name)
    }
}
