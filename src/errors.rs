use thiserror::Error;

#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum CccError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Provider '{0}' not found")]
    ProviderNotFound(String),

    #[error("Provider '{0}' already exists")]
    ProviderAlreadyExists(String),

    #[error("Health check failed for '{name}': {reason}")]
    HealthCheckFailed { name: String, reason: String },

    #[error("Invalid arguments: {0}")]
    InvalidArgs(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("TOML serialization error: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error("TOML deserialization error: {0}")]
    TomlDe(#[from] toml::de::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
}
