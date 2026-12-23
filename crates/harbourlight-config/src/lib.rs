//! Per-app configuration. The generator writes it as `harbourlight.json`
//! beside the runtime shell; the shell reads it at startup.

use serde::{Deserialize, Serialize};
use thiserror::Error;
use url::Url;
use uuid::Uuid;

/// File name the generator writes and the shell reads.
pub const CONFIG_FILE_NAME: &str = "harbourlight.json";

/// One wrapped web app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    pub name:       String,
    pub url:        Url,
    /// Selects this app's isolated storage. The 16 bytes feed Tauri's
    /// `profile_identifier`.
    pub profile_id: Uuid,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid config: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("app name is empty")]
    EmptyName,
    #[error("unsupported URL scheme: {0}")]
    UnsupportedScheme(String),
}

impl AppConfig {
    /// Parse and validate a config document.
    pub fn from_json(json: &str) -> Result<Self, ConfigError> {
        let config: Self = serde_json::from_str(json)?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), ConfigError> {
        if self.name.trim().is_empty() {
            return Err(ConfigError::EmptyName);
        }
        match self.url.scheme() {
            "http" | "https" => Ok(()),
            other => Err(ConfigError::UnsupportedScheme(other.to_owned())),
        }
    }

    /// Storage identifier bytes for the webview profile.
    pub fn profile_bytes(&self) -> [u8; 16] {
        *self.profile_id.as_bytes()
    }
}
