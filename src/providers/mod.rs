pub mod api;
pub mod session;

use std::time::Duration;

use async_trait::async_trait;

use crate::config::ProviderType;

/// Result of a health-check probe.
#[derive(Debug, Clone)]
pub struct HealthStatus {
    /// Whether the provider responded successfully.
    pub reachable: bool,
    /// Round-trip latency.
    pub latency: Duration,
    /// Human-readable status message.
    pub message: String,
}

impl HealthStatus {
    pub fn ok(latency: Duration) -> Self {
        Self {
            reachable: true,
            latency,
            message: "OK".into(),
        }
    }

    pub fn err(latency: Duration, reason: impl Into<String>) -> Self {
        Self {
            reachable: false,
            latency,
            message: reason.into(),
        }
    }
}

/// Unified trait for every credential backend.
#[async_trait]
#[allow(dead_code)]
pub trait ModelProvider: Send + Sync {
    /// Probe the remote endpoint and return a health status.
    async fn check_health(&self) -> HealthStatus;

    /// Display name (the user-defined alias).
    fn get_name(&self) -> &str;

    /// Whether this is an API-key or session-token provider.
    fn get_type(&self) -> ProviderType;

    /// Model identifier.
    fn get_model(&self) -> &str;
}

/// Build a boxed `ModelProvider` from a config entry.
pub fn build_provider(entry: &crate::config::ProviderEntry) -> Box<dyn ModelProvider> {
    match entry.provider_type {
        ProviderType::Api => Box::new(api::ApiProvider {
            name: entry.name.clone(),
            api_key: entry.api_key.clone().unwrap_or_default(),
            base_url: entry.base_url.clone().unwrap_or_default(),
            model: entry.model.clone(),
            api_style: entry.effective_api_style(),
        }),
        ProviderType::Session => Box::new(session::SessionProvider {
            name: entry.name.clone(),
            session_token: entry.session_token.clone().unwrap_or_default(),
            model: entry.model.clone(),
        }),
    }
}
