use std::time::Instant;

use async_trait::async_trait;
use reqwest::Client;

use super::{HealthStatus, ModelProvider};
use crate::config::{ApiStyle, ProviderType};

/// Provider backed by a standard API key.
/// Supports both OpenAI-compatible and Anthropic-compatible endpoints.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ApiProvider {
    pub name: String,
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub api_style: ApiStyle,
}

impl ApiProvider {
    fn build_client(&self) -> Result<Client, HealthStatus> {
        Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e| {
                HealthStatus::err(
                    std::time::Duration::ZERO,
                    format!("client build error: {e}"),
                )
            })
    }

    /// OpenAI-style probe: `GET /v1/models` with Bearer token.
    async fn check_openai(&self) -> HealthStatus {
        let url = format!("{}/v1/models", self.base_url.trim_end_matches('/'));
        let start = Instant::now();

        let client = match self.build_client() {
            Ok(c) => c,
            Err(mut hs) => {
                hs.latency = start.elapsed();
                return hs;
            }
        };

        match client
            .get(&url)
            .header("Authorization", format!("Bearer {}", self.api_key))
            // Some providers use a custom `api-key` header (e.g. Xiaomi MiMo)
            .header("api-key", &self.api_key)
            .send()
            .await
        {
            Ok(resp) => {
                let latency = start.elapsed();
                if resp.status().is_success() {
                    HealthStatus::ok(latency)
                } else {
                    HealthStatus::err(latency, format!("HTTP {}", resp.status()))
                }
            }
            Err(e) => HealthStatus::err(start.elapsed(), format!("{e}")),
        }
    }

    /// Anthropic-style probe: `POST /v1/messages` with an intentionally
    /// minimal body.  We expect 400 (bad request) as "reachable" — the
    /// endpoint exists, the auth header was accepted, and the server is
    /// processing requests.  401/403 means auth failure.
    ///
    /// Sends **both** `x-api-key` (native Anthropic) and `Authorization:
    /// Bearer` (proxy convention) so that either authentication scheme works.
    async fn check_anthropic(&self) -> HealthStatus {
        let url = format!("{}/v1/messages", self.base_url.trim_end_matches('/'));
        let start = Instant::now();

        let client = match self.build_client() {
            Ok(c) => c,
            Err(mut hs) => {
                hs.latency = start.elapsed();
                return hs;
            }
        };

        // Minimal valid-shaped request — will return 400 because `messages`
        // array is empty, but that confirms the endpoint is alive.
        let body = serde_json::json!({
            "model": &self.model,
            "max_tokens": 1,
            "messages": []
        });

        match client
            .post(&url)
            // Native Anthropic header
            .header("x-api-key", &self.api_key)
            // Proxy/third-party convention (many CN proxies expect this)
            .header("Authorization", format!("Bearer {}", self.api_key))
            // Custom header used by some platforms (e.g. Xiaomi MiMo)
            .header("api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&body)
            .send()
            .await
        {
            Ok(resp) => {
                let latency = start.elapsed();
                let status = resp.status();
                if status.is_success() {
                    // Unlikely with an empty messages array, but still fine.
                    HealthStatus::ok(latency)
                } else if status.as_u16() == 400 {
                    // 400 = endpoint alive, auth OK, just bad payload — that's
                    // exactly what we want from a health probe.
                    HealthStatus::ok(latency)
                } else {
                    HealthStatus::err(latency, format!("HTTP {}", status))
                }
            }
            Err(e) => HealthStatus::err(start.elapsed(), format!("{e}")),
        }
    }
}

#[async_trait]
impl ModelProvider for ApiProvider {
    async fn check_health(&self) -> HealthStatus {
        match self.api_style {
            ApiStyle::Openai => self.check_openai().await,
            ApiStyle::Anthropic => self.check_anthropic().await,
        }
    }

    fn get_name(&self) -> &str {
        &self.name
    }

    fn get_type(&self) -> ProviderType {
        ProviderType::Api
    }

    fn get_model(&self) -> &str {
        &self.model
    }
}
