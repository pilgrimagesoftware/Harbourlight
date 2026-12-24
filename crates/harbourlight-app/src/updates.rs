//! In-app update checking against GitHub Releases and Homebrew detection.

use std::io::Read;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use url::Url;

use crate::constants::{
    ALLOWED_RELEASE_PREFIX, HOMEBREW_UPGRADE_CMD, LATEST_RELEASE_API_URL, LATEST_RELEASE_PAGE_URL,
    MAX_RELEASE_JSON_BYTES, UPDATE_REQUEST_TIMEOUT_SECS,
};
use crate::registry::UpdateFrequency;

/// How this copy of `Harbourlight` appears to have been installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InstallMethod {
    Homebrew,
    Direct,
}

/// Parsed metadata from GitHub's `releases/latest` endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version:  String,
    pub name:     Option<String>,
    pub html_url: String,
}

/// Result returned to the launcher UI after checking for updates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UpdateStatus {
    pub current_version:  String,
    pub latest_version:   String,
    pub release_name:     Option<String>,
    pub release_url:      String,
    pub update_available: bool,
    pub install_method:   InstallMethod,
    pub upgrade_command:  Option<String>,
    pub checked_at:       u64,
}

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("response exceeds maximum size of {MAX_RELEASE_JSON_BYTES} bytes")]
    TooLarge,
    #[error("response is not valid UTF-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error("invalid release JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid release version tag: {0}")]
    InvalidVersion(String),
    #[error("release link is not permitted: {0}")]
    DisallowedUrl(String),
    #[error("failed to open release page: {0}")]
    OpenFailed(#[from] std::io::Error),
}

#[derive(Debug, Deserialize)]
struct GitHubRelease {
    tag_name: String,
    html_url: Option<String>,
    name:     Option<String>,
}

/// Current Unix timestamp in seconds.
pub fn current_epoch_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH)
                     .unwrap_or_default()
                     .as_secs()
}

/// Return `true` when automatic update checks are enabled and either no check
/// has run yet or the configured frequency interval has elapsed.
pub fn is_check_due(last_checked_epoch_secs: Option<u64>, now_epoch_secs: u64, enabled: bool,
                    frequency: UpdateFrequency)
                    -> bool {
    if !enabled {
        return false;
    }
    match last_checked_epoch_secs {
        None => true,
        Some(prev) => now_epoch_secs.saturating_sub(prev) >= frequency.interval_secs(),
    }
}

/// Parse a stable `MAJOR.MINOR.PATCH` version string (with optional leading `v`
/// and `+build` metadata). Prerelease tags containing `-` return `None`.
pub fn parse_version(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim();
    let without_v = trimmed.strip_prefix('v')
                           .or_else(|| trimmed.strip_prefix('V'))
                           .unwrap_or(trimmed);
    let without_build = without_v.split('+').next()?;
    if without_build.contains('-') {
        return None;
    }
    let mut parts = without_build.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

/// Return `true` when `latest` is a valid stable version newer than `current`.
pub fn is_update_available(current: &str, latest: &str) -> bool {
    match (parse_version(current), parse_version(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

/// Validate that a release URL points to Harbourlight's GitHub Releases over
/// HTTPS.
pub fn is_allowed_release_url(raw: &str) -> bool {
    let Ok(url) = Url::parse(raw)
    else {
        return false;
    };
    if url.scheme() != "https"
       || url.host_str() != Some("github.com")
       || !url.username().is_empty()
       || url.password().is_some()
       || url.port().is_some()
    {
        return false;
    }
    let Some(expected) = ALLOWED_RELEASE_PREFIX.strip_prefix("https://github.com")
    else {
        return false;
    };
    let path = url.path();
    path == expected
    || path.strip_prefix(expected)
           .is_some_and(|rest| rest.starts_with('/'))
}

fn read_bounded(reader: impl Read, limit: usize) -> Result<Vec<u8>, UpdateError> {
    let mut buf = Vec::new();
    let max_read = (limit as u64).saturating_add(1);
    reader.take(max_read)
          .read_to_end(&mut buf)
          .map_err(UpdateError::OpenFailed)?;
    if buf.len() > limit {
        return Err(UpdateError::TooLarge);
    }
    Ok(buf)
}

/// Parse GitHub's `releases/latest` JSON body into validated `ReleaseInfo`.
pub fn parse_release_json(raw: &str) -> Result<ReleaseInfo, UpdateError> {
    let payload: GitHubRelease = serde_json::from_str(raw)?;
    let tag_name = payload.tag_name.trim().to_owned();
    if parse_version(&tag_name).is_none() {
        return Err(UpdateError::InvalidVersion(tag_name));
    }
    let version = tag_name.strip_prefix('v')
                          .or_else(|| tag_name.strip_prefix('V'))
                          .unwrap_or(&tag_name)
                          .to_owned();
    let html_url = payload.html_url
                          .map(|u| u.trim().to_owned())
                          .filter(|u| is_allowed_release_url(u))
                          .unwrap_or_else(|| LATEST_RELEASE_PAGE_URL.to_owned());
    let name = payload.name
                      .map(|n| n.trim().to_owned())
                      .filter(|n| !n.is_empty());
    Ok(ReleaseInfo { tag_name,
                     version,
                     name,
                     html_url })
}

/// Fetch and parse release metadata from `url` with a bounded response body.
pub fn fetch_latest_release(url: &str) -> Result<ReleaseInfo, UpdateError> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(UPDATE_REQUEST_TIMEOUT_SECS))
        .user_agent(concat!("Harbourlight/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let response = client.get(url)
                         .header(reqwest::header::ACCEPT, "application/vnd.github+json")
                         .send()?
                         .error_for_status()?;
    let bytes = read_bounded(response, MAX_RELEASE_JSON_BYTES)?;
    let text = String::from_utf8(bytes)?;
    parse_release_json(&text)
}

/// Pure helper checking whether `exe_path` looks like a macOS app bundle
/// installed inside `app_roots` while a Homebrew Caskroom receipt exists.
pub fn detect_install_method_with_roots(exe_path: &Path, app_roots: &[&Path],
                                        caskroom_dirs: &[&Path])
                                        -> InstallMethod {
    let in_app_bundle = exe_path.to_string_lossy().contains(".app/Contents/MacOS/");
    let under_root = app_roots.iter().any(|root| exe_path.starts_with(root));
    let cask_installed = caskroom_dirs.iter().any(|dir| dir.is_dir());
    if in_app_bundle && under_root && cask_installed {
        InstallMethod::Homebrew
    }
    else {
        InstallMethod::Direct
    }
}

/// Detect whether the running Harbourlight binary is managed by Homebrew cask.
pub fn detect_install_method(exe_path: Option<&Path>) -> InstallMethod {
    #[cfg(target_os = "macos")]
    {
        let Some(exe) = exe_path
        else {
            return InstallMethod::Direct;
        };
        let system_apps = std::path::PathBuf::from("/Applications");
        let user_apps =
            std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join("Applications"));
        let mut app_roots: Vec<&Path> = vec![system_apps.as_path()];
        if let Some(ref home_apps) = user_apps {
            app_roots.push(home_apps.as_path());
        }
        let caskrooms = [Path::new("/opt/homebrew/Caskroom/harbourlight"),
                         Path::new("/usr/local/Caskroom/harbourlight")];
        detect_install_method_with_roots(exe, &app_roots, &caskrooms)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = exe_path;
        InstallMethod::Direct
    }
}

/// Check `api_url` for a newer Harbourlight release and assemble UI status.
pub fn check_for_updates_at(api_url: &str, current_version: &str, exe_path: Option<&Path>,
                            now_epoch_secs: u64)
                            -> Result<UpdateStatus, UpdateError> {
    let release = fetch_latest_release(api_url)?;
    let update_available = is_update_available(current_version, &release.version);
    let install_method = detect_install_method(exe_path);
    let upgrade_command = match install_method {
        InstallMethod::Homebrew => Some(HOMEBREW_UPGRADE_CMD.to_owned()),
        InstallMethod::Direct => None,
    };
    Ok(UpdateStatus { current_version: current_version.to_owned(),
                      latest_version: release.version,
                      release_name: release.name,
                      release_url: release.html_url,
                      update_available,
                      install_method,
                      upgrade_command,
                      checked_at: now_epoch_secs })
}

/// Convenience wrapper targeting Harbourlight's official GitHub Releases API.
pub fn check_for_updates_default() -> Result<UpdateStatus, UpdateError> {
    let exe_path = std::env::current_exe().ok();
    check_for_updates_at(LATEST_RELEASE_API_URL,
                         env!("CARGO_PKG_VERSION"),
                         exe_path.as_deref(),
                         current_epoch_secs())
}

/// Open a validated Harbourlight GitHub Releases URL in the default browser.
pub fn open_release_url(raw_url: &str) -> Result<(), UpdateError> {
    if !is_allowed_release_url(raw_url) {
        return Err(UpdateError::DisallowedUrl(raw_url.to_owned()));
    }
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(raw_url);
        c
    };
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(raw_url);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("rundll32");
        c.args(["url.dll,FileProtocolHandler", raw_url]);
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    let mut cmd = Command::new("xdg-open");
    cmd.spawn()?;
    Ok(())
}
