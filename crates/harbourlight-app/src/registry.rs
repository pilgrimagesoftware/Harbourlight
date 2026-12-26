//! Persistent registry of created Harbourlight web apps and path helpers.

use std::fmt;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use harbourlight_config::Theme;
use harbourlight_gen::sanitize_app_file_name;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use url::Url;
use uuid::Uuid;

use crate::constants::{
    APPS_REGISTRY_FILE, BUNDLE_RESOURCES_DIR, DATA_ROOT_DIR, DEFAULT_APPS_SUBDIR, SETTINGS_FILE,
    SHELL_BIN_UNIX, SHELL_BIN_WINDOWS,
};

fn default_auto_check_updates() -> bool {
    true
}

/// How often automatic background update checks run when enabled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdateFrequency {
    #[default]
    Daily,
    Weekly,
    Monthly,
}

impl UpdateFrequency {
    /// Interval in seconds between automatic update checks.
    pub const fn interval_secs(self) -> u64 {
        match self {
            Self::Daily => 24 * 60 * 60,
            Self::Weekly => 7 * 24 * 60 * 60,
            Self::Monthly => 30 * 24 * 60 * 60,
        }
    }
}

impl fmt::Display for UpdateFrequency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Daily => f.write_str("daily"),
            Self::Weekly => f.write_str("weekly"),
            Self::Monthly => f.write_str("monthly"),
        }
    }
}

impl FromStr for UpdateFrequency {
    type Err = RegistryError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "daily" => Ok(Self::Daily),
            "weekly" => Ok(Self::Weekly),
            "monthly" => Ok(Self::Monthly),
            other => Err(RegistryError::InvalidUpdateFrequency(other.to_owned())),
        }
    }
}

/// Subset of `AppSettings` exposed for the update-preferences UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePreferences {
    pub auto_check_updates:     bool,
    pub update_check_frequency: UpdateFrequency,
}

/// Launcher-wide preferences stored in `settings.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default)]
    pub theme:                  Theme,
    #[serde(default = "default_auto_check_updates")]
    pub auto_check_updates:     bool,
    #[serde(default)]
    pub update_check_frequency: UpdateFrequency,
    #[serde(default)]
    pub last_update_check:      Option<u64>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self { theme:                  Theme::default(),
               auto_check_updates:     default_auto_check_updates(),
               update_check_frequency: UpdateFrequency::default(),
               last_update_check:      None, }
    }
}

impl AppSettings {
    /// Extract the user-configurable update-check preferences.
    pub fn update_preferences(&self) -> UpdatePreferences {
        UpdatePreferences { auto_check_updates:     self.auto_check_updates,
                            update_check_frequency: self.update_check_frequency, }
    }
}

/// A generated web app tracked by the desktop launcher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppEntry {
    pub profile_id:   Uuid,
    pub name:         String,
    pub url:          Url,
    pub bundle_id:    String,
    pub app_path:     PathBuf,
    #[serde(default)]
    pub theme:        Theme,
    /// SHA-256 of the `harbourlight-shell` this bundle was built from.
    #[serde(default)]
    pub shell_sha256: Option<String>,
}

/// View of an `AppEntry` returned to the UI with live existence status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AppSummary {
    pub profile_id: Uuid,
    pub name:       String,
    pub url:        Url,
    pub bundle_id:  String,
    pub app_path:   PathBuf,
    pub theme:      Theme,
    pub exists:     bool,
    pub outdated:   bool,
}

impl AppEntry {
    /// Summary with `outdated` always `false`: no bundled shell hash is
    /// supplied, so there is nothing to compare against.
    pub fn into_summary(self) -> AppSummary {
        self.into_summary_with(None)
    }

    /// Summary comparing the recorded shell hash with `current_shell_sha256`.
    pub fn into_summary_with(self, current_shell_sha256: Option<&str>) -> AppSummary {
        let exists = self.app_path.exists();
        let outdated = is_outdated(exists, self.shell_sha256.as_deref(), current_shell_sha256);
        AppSummary { profile_id: self.profile_id,
                     name: self.name,
                     url: self.url,
                     bundle_id: self.bundle_id,
                     app_path: self.app_path,
                     theme: self.theme,
                     exists,
                     outdated }
    }
}

/// An app is outdated when its bundle exists and was not built from the
/// current shell. Entries without a recorded hash (created before hashes were
/// tracked) count as outdated, since their shell version is unknown. The check
/// tracks the runtime shell binary only, not generator output.
pub fn is_outdated(bundle_exists: bool, recorded: Option<&str>, current: Option<&str>) -> bool {
    bundle_exists && current.is_some_and(|current| recorded != Some(current))
}

/// Where the host platform places a bundle for `name` inside `output_dir`.
pub fn planned_app_path(output_dir: &Path, name: &str) -> PathBuf {
    let stem = sanitize_app_file_name(name);
    if cfg!(target_os = "macos") {
        output_dir.join(format!("{stem}.app"))
    }
    else {
        output_dir.join(stem)
    }
}

#[derive(Debug, Error)]
pub enum RegistryError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid registry JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("bundled runtime shell not found beside the app or in Resources")]
    ShellNotFound,
    #[error("app not found in registry: {0}")]
    NotFound(Uuid),
    #[error("app bundle already exists at {0}")]
    AlreadyExists(PathBuf),
    #[error("invalid update check frequency '{0}' (expected daily, weekly, or monthly)")]
    InvalidUpdateFrequency(String),
}

/// Path to `apps.json` under the OS app-data directory.
pub fn registry_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(DATA_ROOT_DIR).join(APPS_REGISTRY_FILE)
}

/// Path to `settings.json` under the OS app-data directory.
pub fn settings_path(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join(DATA_ROOT_DIR).join(SETTINGS_FILE)
}

fn write_json_atomic(path: &Path, json: &str, fallback_name: &str) -> Result<(), RegistryError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file_name = path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(fallback_name);
    let tmp = path.with_file_name(format!(".{file_name}.tmp-{}", Uuid::new_v4()));
    let write_res = (|| -> Result<(), std::io::Error> {
        let mut file = File::create(&tmp)?;
        file.write_all(json.as_bytes())?;
        file.flush()?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(err.into());
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(err.into());
    }
    Ok(())
}

/// Load launcher settings from `path` (defaulting when absent).
pub fn load_settings(path: &Path) -> Result<AppSettings, RegistryError> {
    if !path.is_file() {
        return Ok(AppSettings::default());
    }
    let raw = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&raw)?)
}

/// Atomically persist launcher settings to `path`.
pub fn save_settings(path: &Path, settings: &AppSettings) -> Result<(), RegistryError> {
    let json = serde_json::to_string_pretty(settings)?;
    write_json_atomic(path, &json, SETTINGS_FILE)
}

/// Default folder where newly generated web apps are placed.
pub fn default_apps_dir(app_data_dir: &Path, home_dir: Option<&Path>) -> PathBuf {
    if cfg!(target_os = "macos")
       && let Some(home) = home_dir
    {
        return home.join("Applications");
    }
    app_data_dir.join(DATA_ROOT_DIR).join(DEFAULT_APPS_SUBDIR)
}

/// Candidate locations for the bundled `harbourlight-shell` executable:
/// beside the launcher executable, then macOS `Contents/Resources/`.
pub fn shell_binary_candidates(exe_dir: &Path) -> [PathBuf; 2] {
    let bin_name = if cfg!(target_os = "windows") {
        SHELL_BIN_WINDOWS
    }
    else {
        SHELL_BIN_UNIX
    };
    [exe_dir.join(bin_name),
     exe_dir.join(BUNDLE_RESOURCES_DIR).join(bin_name)]
}

/// Locate the bundled `harbourlight-shell` executable.
pub fn locate_shell_binary(exe_dir: &Path) -> Result<PathBuf, RegistryError> {
    shell_binary_candidates(exe_dir).into_iter()
                                    .find(|path| path.is_file())
                                    .ok_or(RegistryError::ShellNotFound)
}

/// Load all tracked apps from `path` (returning empty when the file does not
/// exist yet).
pub fn load_registry(path: &Path) -> Result<Vec<AppEntry>, RegistryError> {
    if !path.is_file() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)?;
    let mut entries: Vec<AppEntry> = serde_json::from_str(&raw)?;
    entries.sort_by_key(|entry| entry.name.to_ascii_lowercase());
    Ok(entries)
}

/// Atomically write the app registry to `path`.
pub fn save_registry(path: &Path, entries: &[AppEntry]) -> Result<(), RegistryError> {
    let json = serde_json::to_string_pretty(entries)?;
    write_json_atomic(path, &json, APPS_REGISTRY_FILE)
}

/// Look up the runtime executable inside a generated app directory or bundle.
pub fn generated_app_executable(app_path: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        app_path.join("Contents/MacOS").join(SHELL_BIN_UNIX)
    }
    else if cfg!(target_os = "windows") {
        app_path.join(SHELL_BIN_WINDOWS)
    }
    else {
        app_path.join(SHELL_BIN_UNIX)
    }
}

/// Return an error when `app_path` already exists on disk so recreation never
/// overwrites an existing app bundle or folder.
pub fn ensure_bundle_missing(app_path: &Path) -> Result<(), RegistryError> {
    if app_path.exists() {
        return Err(RegistryError::AlreadyExists(app_path.to_path_buf()));
    }
    Ok(())
}

/// Choose the output directory for recreating a missing bundle, reusing its
/// original parent directory when present or falling back to `fallback_dir`.
pub fn plan_recreate_output_dir(app_path: &Path, fallback_dir: &Path) -> PathBuf {
    app_path.parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .map_or_else(|| fallback_dir.to_path_buf(), Path::to_path_buf)
}

/// Locate the existing icon stored inside a generated app bundle or folder.
pub fn existing_bundle_icon(app_path: &Path) -> Option<PathBuf> {
    if cfg!(target_os = "macos") {
        let icns = app_path.join("Contents/Resources/AppIcon.icns");
        icns.is_file().then_some(icns)
    }
    else if cfg!(target_os = "windows") {
        let ico = app_path.join("icon.ico");
        ico.is_file().then_some(ico)
    }
    else {
        let png = app_path.join("icon.png");
        if png.is_file() {
            return Some(png);
        }
        let svg = app_path.join("icon.svg");
        svg.is_file().then_some(svg)
    }
}
