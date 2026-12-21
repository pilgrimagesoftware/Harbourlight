//! Locating the per-app config and deriving per-app storage paths.

#[cfg(target_os = "macos")]
pub mod blocker;
#[cfg(target_os = "linux")]
pub mod blocker_linux;
#[cfg(target_os = "windows")]
pub mod blocker_windows;
pub mod constants;

use std::path::{Path, PathBuf};

use harbourlight_blocker::{
    BLOCKLIST_FILE_NAME, BLOCKLISTS_DIR_NAME, FilterList, default_filter_list, parse_filter_list,
};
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

/// Load filter lists beside the executable or in macOS `Contents/Resources`:
///
/// 1. If a `blocklists/` directory contains any `.txt` files, each file is
///    loaded as its own `FilterList` (sorted by filename) so each compiles
///    into a separate `WKContentRuleList` under Apple's per-list rule limit.
/// 2. Otherwise, if a single `blocklist.txt` exists, load it as one list.
/// 3. Otherwise, fall back to the built-in starter list.
pub fn load_blocklists(exe_dir: &Path) -> Vec<FilterList> {
    let dir_candidates = [
        exe_dir.join(BLOCKLISTS_DIR_NAME),
        exe_dir.join(BUNDLE_RESOURCES_DIR).join(BLOCKLISTS_DIR_NAME),
    ];
    for dir in dir_candidates {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            let mut paths: Vec<PathBuf> = entries
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| {
                    path.is_file()
                        && path
                            .extension()
                            .and_then(|ext| ext.to_str())
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
                })
                .collect();
            paths.sort();
            if !paths.is_empty() {
                let mut lists = Vec::with_capacity(paths.len());
                for path in paths {
                    if let Ok(text) = std::fs::read_to_string(&path) {
                        let name = path
                            .file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("list")
                            .to_owned();
                        lists.push(FilterList {
                            name,
                            rules: parse_filter_list(&text),
                        });
                    }
                }
                if !lists.is_empty() {
                    return lists;
                }
            }
        }
    }

    let file_candidates = [
        exe_dir.join(BLOCKLIST_FILE_NAME),
        exe_dir.join(BUNDLE_RESOURCES_DIR).join(BLOCKLIST_FILE_NAME),
    ];
    for path in file_candidates {
        if path.is_file()
            && let Ok(text) = std::fs::read_to_string(&path)
        {
            return vec![FilterList {
                name: "custom".to_owned(),
                rules: parse_filter_list(&text),
            }];
        }
    }

    vec![default_filter_list()]
}

/// Convenience helper returning the first list's rules (or defaults).
pub fn load_blocklist(exe_dir: &Path) -> Vec<String> {
    load_blocklists(exe_dir)
        .into_iter()
        .next()
        .map(|list| list.rules)
        .unwrap_or_default()
}
