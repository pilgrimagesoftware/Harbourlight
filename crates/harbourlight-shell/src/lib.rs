//! Locating the per-app config and deriving per-app storage paths.

#[cfg(target_os = "macos")]
pub mod blocker;
#[cfg(target_os = "linux")]
pub mod blocker_linux;
#[cfg(target_os = "windows")]
pub mod blocker_windows;
pub mod constants;
pub mod updater;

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
    [exe_dir.join(CONFIG_FILE_NAME),
     exe_dir.join(BUNDLE_RESOURCES_DIR).join(CONFIG_FILE_NAME)]
}

/// Load the config from the first candidate path that exists.
pub fn load_config(exe_dir: &Path) -> Result<AppConfig, ShellError> {
    let path = config_candidates(exe_dir).into_iter()
                                         .find(|path| path.is_file())
                                         .ok_or(ShellError::ConfigNotFound)?;
    Ok(AppConfig::from_json(&std::fs::read_to_string(path)?)?)
}

/// Where the active filter lists were loaded from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlocklistSource {
    /// Per-app `blocklists/` directory or `blocklist.txt` beside the
    /// executable or in `Contents/Resources/`.
    LocalOverride,
    /// Shared user-data directory (`<app_data_dir>/Harbourlight/blocklists/`).
    Shared,
    /// Built-in starter rules used when no local or shared lists exist yet.
    Default,
}

/// Per-app webview data directory under the OS app-data directory.
pub fn data_directory(app_data_dir: &Path, profile_id: &Uuid) -> PathBuf {
    app_data_dir.join(DATA_ROOT_DIR)
                .join(profile_id.to_string())
}

/// Shared filter-list directory under the OS app-data directory.
pub fn shared_blocklists_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(DATA_ROOT_DIR).join(BLOCKLISTS_DIR_NAME)
}

fn load_blocklists_from_dir(dir: &Path) -> Vec<FilterList> {
    let Ok(entries) = std::fs::read_dir(dir)
    else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok)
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

    let mut lists = Vec::with_capacity(paths.len());
    for path in paths {
        if let Ok(text) = std::fs::read_to_string(&path) {
            let name = path.file_stem()
                           .and_then(|s| s.to_str())
                           .unwrap_or("list")
                           .to_owned();
            lists.push(FilterList { name,
                                    rules: parse_filter_list(&text) });
        }
    }
    lists
}

/// Load filter lists in precedence order and report where they came from:
///
/// 1. Per-app `blocklists/*.txt` beside the executable or in macOS
///    `Contents/Resources/`.
/// 2. Per-app `blocklist.txt` beside the executable or in macOS
///    `Contents/Resources/`.
/// 3. Shared `shared_dir/*.txt` (when supplied and non-empty).
/// 4. Built-in starter rules.
pub fn load_blocklists_with_source(exe_dir: &Path, shared_dir: Option<&Path>)
                                   -> (Vec<FilterList>, BlocklistSource) {
    let dir_candidates = [exe_dir.join(BLOCKLISTS_DIR_NAME),
                          exe_dir.join(BUNDLE_RESOURCES_DIR).join(BLOCKLISTS_DIR_NAME)];
    for dir in dir_candidates {
        let lists = load_blocklists_from_dir(&dir);
        if !lists.is_empty() {
            return (lists, BlocklistSource::LocalOverride);
        }
    }

    let file_candidates = [exe_dir.join(BLOCKLIST_FILE_NAME),
                           exe_dir.join(BUNDLE_RESOURCES_DIR).join(BLOCKLIST_FILE_NAME)];
    for path in file_candidates {
        if path.is_file()
           && let Ok(text) = std::fs::read_to_string(&path)
        {
            return (vec![FilterList { name:  "custom".to_owned(),
                                      rules: parse_filter_list(&text), }],
                    BlocklistSource::LocalOverride);
        }
    }

    if let Some(dir) = shared_dir {
        let lists = load_blocklists_from_dir(dir);
        if !lists.is_empty() {
            return (lists, BlocklistSource::Shared);
        }
    }

    (vec![default_filter_list()], BlocklistSource::Default)
}

/// Load filter lists beside the executable or in macOS `Contents/Resources`,
/// falling back to the built-in starter list.
pub fn load_blocklists(exe_dir: &Path) -> Vec<FilterList> {
    load_blocklists_with_source(exe_dir, None).0
}

/// Convenience helper returning the first list's rules (or defaults).
pub fn load_blocklist(exe_dir: &Path) -> Vec<String> {
    load_blocklists(exe_dir).into_iter()
                            .next()
                            .map(|list| list.rules)
                            .unwrap_or_default()
}
