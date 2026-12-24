//! Generate standalone Harbourlight app bundles and portable app folders for
//! macOS (`.app`), Linux (`.desktop`), and Windows (`.exe` + `.lnk`).

pub mod constants;
mod linux;
mod macos;
mod windows;

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "macos", target_os = "windows"))]
use std::process::Command;

use harbourlight_config::{AppConfig, ConfigError, Theme};
pub use linux::{generate_linux_app, render_desktop_entry};
pub use macos::{generate_macos_bundle, render_info_plist};
use thiserror::Error;
use url::Url;
use uuid::Uuid;
pub use windows::generate_windows_app;

use crate::constants::{BUNDLE_ID_PREFIX, FALLBACK_APP_NAME, FALLBACK_BUNDLE_SLUG};

/// Target operating system layout produced by `harbourlight-gen`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetPlatform {
    Macos,
    Linux,
    Windows,
}

impl TargetPlatform {
    /// Return the default target matching the current host OS.
    pub fn host() -> Self {
        if cfg!(target_os = "windows") {
            Self::Windows
        }
        else if cfg!(target_os = "linux") {
            Self::Linux
        }
        else {
            Self::Macos
        }
    }
}

/// Inputs for generating a standalone app bundle or portable app folder.
#[derive(Debug, Clone)]
pub struct GenOptions {
    pub name:       String,
    pub url:        Url,
    pub shell_bin:  PathBuf,
    pub output_dir: PathBuf,
    pub icon:       Option<PathBuf>,
    pub blocklists: Option<PathBuf>,
    pub bundle_id:  Option<String>,
    pub profile_id: Option<Uuid>,
    pub theme:      Theme,
    pub sign:       bool,
    pub overwrite:  bool,
}

#[derive(Debug, Error)]
pub enum GenError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("cannot serialize config: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("shell binary not found: {0}")]
    ShellNotFound(PathBuf),
    #[error("icon file not found: {0}")]
    IconNotFound(PathBuf),
    #[error("unsupported icon format (expected .icns or .png): {0}")]
    UnsupportedIconFormat(PathBuf),
    #[error("blocklists directory not found: {0}")]
    BlocklistsNotFound(PathBuf),
    #[error("blocklists directory contains no .txt filter lists: {0}")]
    NoBlocklists(PathBuf),
    #[error("bundle already exists: {0} (pass --overwrite to replace it)")]
    OutputExists(PathBuf),
    #[error("invalid bundle identifier: {0}")]
    InvalidBundleId(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("command `{command}` failed: {stderr}")]
    CommandFailed { command: String, stderr: String },
    #[error("codesigning is only supported on macOS")]
    SigningUnsupported,
    #[error("converting PNG icons to .icns is only supported on macOS")]
    IconConversionUnsupported,
}

/// Removes a staging directory on drop unless disarmed after rename.
pub(crate) struct CleanupDir {
    path:  PathBuf,
    armed: bool,
}

impl CleanupDir {
    pub(crate) fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    pub(crate) fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for CleanupDir {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}

/// Validated inputs and paths shared across platform generators.
pub(crate) struct PreparedApp {
    pub(crate) config:          AppConfig,
    pub(crate) config_json:     String,
    pub(crate) bundle_id:       String,
    pub(crate) app_name:        String,
    pub(crate) blocklist_files: Vec<PathBuf>,
    pub(crate) final_path:      PathBuf,
    pub(crate) staging_path:    PathBuf,
}

/// Derive a reverse-DNS bundle identifier from a human-readable app name.
pub fn derive_bundle_id(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        }
        else if !slug.is_empty() && !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() {
        FALLBACK_BUNDLE_SLUG
    }
    else {
        slug
    };
    format!("{BUNDLE_ID_PREFIX}.{slug}")
}

/// Sanitize an app name for use as a bundle or folder stem.
pub fn sanitize_app_file_name(name: &str) -> String {
    let cleaned: String = name.chars()
                              .filter(|ch| !matches!(ch, '/' | '\\' | ':' | '\0'))
                              .filter(|ch| !ch.is_control())
                              .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        FALLBACK_APP_NAME.to_owned()
    }
    else {
        trimmed.to_owned()
    }
}

fn validate_bundle_id(bundle_id: &str) -> Result<(), GenError> {
    let trimmed = bundle_id.trim();
    if trimmed.is_empty()
       || !trimmed.chars()
                  .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
    {
        return Err(GenError::InvalidBundleId(bundle_id.to_owned()));
    }
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub(crate) fn run_command(mut cmd: Command, label: &str) -> Result<(), GenError> {
    let output = cmd.output()?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(GenError::CommandFailed { command: label.to_owned(),
                                  stderr })
}

#[cfg(unix)]
pub(crate) fn mark_executable(path: &Path) -> Result<(), std::io::Error> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_mode(perms.mode() | 0o755);
    fs::set_permissions(path, perms)
}

#[cfg(not(unix))]
pub(crate) fn mark_executable(_path: &Path) -> Result<(), std::io::Error> {
    Ok(())
}

fn collect_blocklists(src_dir: &Path) -> Result<Vec<PathBuf>, GenError> {
    if !src_dir.is_dir() {
        return Err(GenError::BlocklistsNotFound(src_dir.to_path_buf()));
    }
    let mut files: Vec<PathBuf> = fs::read_dir(src_dir)?.filter_map(Result::ok)
                                                        .map(|entry| entry.path())
                                                        .filter(|path| {
                                                            path.is_file()
                && path
                    .extension()
                    .and_then(OsStr::to_str)
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"))
                                                        })
                                                        .collect();
    files.sort();
    if files.is_empty() {
        return Err(GenError::NoBlocklists(src_dir.to_path_buf()));
    }
    Ok(files)
}

pub(crate) fn install_blocklists(files: &[PathBuf], resources_dir: &Path) -> Result<(), GenError> {
    let dest_dir = resources_dir.join("blocklists");
    fs::create_dir_all(&dest_dir)?;
    for src in files {
        if let Some(name) = src.file_name() {
            fs::copy(src, dest_dir.join(name))?;
        }
    }
    Ok(())
}

pub(crate) fn prepare_app(opts: &GenOptions, suffix: &str) -> Result<PreparedApp, GenError> {
    let config = AppConfig { name:       opts.name.clone(),
                             url:        opts.url.clone(),
                             profile_id: opts.profile_id.unwrap_or_else(Uuid::new_v4),
                             theme:      opts.theme, };
    let config_json = serde_json::to_string_pretty(&config)?;
    // Reuse harbourlight-config's validation rules without duplicating them.
    let config = AppConfig::from_json(&config_json)?;

    if !opts.shell_bin.is_file() {
        return Err(GenError::ShellNotFound(opts.shell_bin.clone()));
    }

    let blocklist_files = match opts.blocklists.as_deref() {
        Some(dir) => collect_blocklists(dir)?,
        None => Vec::new(),
    };

    let bundle_id = opts.bundle_id
                        .clone()
                        .unwrap_or_else(|| derive_bundle_id(&config.name));
    validate_bundle_id(&bundle_id)?;

    fs::create_dir_all(&opts.output_dir)?;
    let app_name = sanitize_app_file_name(&config.name);
    let final_path = opts.output_dir.join(format!("{app_name}{suffix}"));
    if final_path.exists() && !opts.overwrite {
        return Err(GenError::OutputExists(final_path));
    }

    let staging_path = opts.output_dir
                           .join(format!(".{app_name}.tmp-{}{suffix}", Uuid::new_v4()));
    Ok(PreparedApp { config,
                     config_json,
                     bundle_id,
                     app_name,
                     blocklist_files,
                     final_path,
                     staging_path })
}

pub(crate) fn finalize_staging(mut cleanup: CleanupDir, staging: &Path, final_path: &Path)
                               -> Result<PathBuf, GenError> {
    if final_path.exists() {
        fs::remove_dir_all(final_path)?;
    }
    fs::rename(staging, final_path)?;
    cleanup.disarm();
    Ok(final_path.to_path_buf())
}

/// Build a standalone app for `target` and return its output path.
pub fn generate_app(opts: &GenOptions, target: TargetPlatform) -> Result<PathBuf, GenError> {
    match target {
        TargetPlatform::Macos => generate_macos_bundle(opts),
        TargetPlatform::Linux => generate_linux_app(opts),
        TargetPlatform::Windows => generate_windows_app(opts),
    }
}
