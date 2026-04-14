use std::time::Instant;

use async_trait::async_trait;
use reqwest::Client;

use super::{HealthStatus, ModelProvider};
use crate::config::ProviderType;

/// Claude session-based provider (subscription token).
///
/// Health-check sends a lightweight request to the Claude API using the
/// session cookie to verify the token is still valid.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct SessionProvider {
    pub name: String,
    pub session_token: String,
    pub model: String,
}

/// Default Claude API base for session-based access.
const CLAUDE_API_BASE: &str = "https://claude.ai";

#[async_trait]
impl ModelProvider for SessionProvider {
    async fn check_health(&self) -> HealthStatus {
        // We probe the /api/organizations endpoint which returns 200 for a
        // valid session token.
        let url = format!("{}/api/organizations", CLAUDE_API_BASE);
        let start = Instant::now();

        let client = match Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
        {
            Ok(c) => c,
            Err(e) => {
                return HealthStatus::err(start.elapsed(), format!("client build error: {e}"));
            }
        };

        let cookie = format!("sessionKey={}", self.session_token);

        match client
            .get(&url)
            .header("Cookie", &cookie)
            .header("User-Agent", "ccc/0.1")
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

    fn get_name(&self) -> &str {
        &self.name
    }

    fn get_type(&self) -> ProviderType {
        ProviderType::Session
    }

    fn get_model(&self) -> &str {
        &self.model
    }
}
