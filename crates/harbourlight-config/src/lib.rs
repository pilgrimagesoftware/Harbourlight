//! Per-app configuration. The generator writes it as `harbourlight.json`
//! beside the runtime shell; the shell reads it at startup.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use url::Url;
use uuid::Uuid;

/// File name the generator writes and the shell reads.
pub const CONFIG_FILE_NAME: &str = "harbourlight.json";

/// Appearance preference for Harbourlight windows and wrapped web apps.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::System => f.write_str("system"),
            Self::Light => f.write_str("light"),
            Self::Dark => f.write_str("dark"),
        }
    }
}

impl FromStr for Theme {
    type Err = ConfigError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "system" => Ok(Self::System),
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            other => Err(ConfigError::InvalidTheme(other.to_owned())),
        }
    }
}

/// One wrapped web app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppConfig {
    pub name:       String,
    pub url:        Url,
    /// Selects this app's isolated storage. The 16 bytes feed Tauri's
    /// `profile_identifier`.
    pub profile_id: Uuid,
    /// Preferred colour scheme for the app window (`system`, `light`, or
    /// `dark`).
    #[serde(default)]
    pub theme:      Theme,
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("invalid config: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("app name is empty")]
    EmptyName,
    #[error("unsupported URL scheme: {0}")]
    UnsupportedScheme(String),
    #[error("invalid theme (expected system, light, or dark): {0}")]
    InvalidTheme(String),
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
