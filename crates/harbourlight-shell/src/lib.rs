//! Locating the per-app config and deriving per-app storage paths.

#[cfg(target_os = "macos")]
pub mod blocker;
pub mod constants;

use std::path::{Path, PathBuf};

use harbourlight_blocker::{BLOCKLIST_FILE_NAME, default_rules, parse_filter_list};
use harbourlight_config::{AppConfig, CONFIG_FILE_NAME, ConfigError};
use thiserror::Error;
use uuid::Uuid;

use crate::constants::{BUNDLE_RESOURCES_DIR, DATA_ROOT_DIR};

#[derive(Debug, Error)]
pub enum ShellError {
    #[error("{CONFIG_FILE_NAME} not found beside the executable")]
    ConfigNotFound,
    #[error("cannot read config: {0}")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Config(#[from] ConfigError),
}

/// Places to look for the config, in order: beside the executable, then the
/// macOS bundle `Resources` directory.
pub fn config_candidates(exe_dir: &Path) -> [PathBuf; 2] {
    [
        exe_dir.join(CONFIG_FILE_NAME),
        exe_dir.join(BUNDLE_RESOURCES_DIR).join(CONFIG_FILE_NAME),
    ]
}

/// Load the config from the first candidate path that exists.
pub fn load_config(exe_dir: &Path) -> Result<AppConfig, ShellError> {
    let path = config_candidates(exe_dir)
        .into_iter()
        .find(|path| path.is_file())
        .ok_or(ShellError::ConfigNotFound)?;
    Ok(AppConfig::from_json(&std::fs::read_to_string(path)?)?)
}

/// Per-app webview data directory under the OS app-data directory.
pub fn data_directory(app_data_dir: &Path, profile_id: &Uuid) -> PathBuf {
    app_data_dir
        .join(DATA_ROOT_DIR)
        .join(profile_id.to_string())
}

/// Load optional custom filter rules from `blocklist.txt` beside the
/// executable or in macOS `Contents/Resources`, falling back to defaults.
pub fn load_blocklist(exe_dir: &Path) -> Vec<String> {
    let candidates = [
        exe_dir.join(BLOCKLIST_FILE_NAME),
        exe_dir.join(BUNDLE_RESOURCES_DIR).join(BLOCKLIST_FILE_NAME),
    ];
    for path in candidates {
        if path.is_file()
            && let Ok(text) = std::fs::read_to_string(&path)
        {
            return parse_filter_list(&text);
        }
    }
    default_rules()
}
