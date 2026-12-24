/// Folder under the OS app-data directory storing Harbourlight state.
pub const DATA_ROOT_DIR: &str = "Harbourlight";

/// File name of the JSON registry tracking created web apps.
pub const APPS_REGISTRY_FILE: &str = "apps.json";

/// File name of the launcher settings JSON (colour scheme preference).
pub const SETTINGS_FILE: &str = "settings.json";

/// Subfolder under `<app_data_dir>/Harbourlight/` for apps on Linux/Windows.
pub const DEFAULT_APPS_SUBDIR: &str = "Apps";

/// macOS bundle layout: executable in `Contents/MacOS`, resources beside it.
pub const BUNDLE_RESOURCES_DIR: &str = "../Resources";

/// Runtime shell binary name on Unix platforms.
pub const SHELL_BIN_UNIX: &str = "harbourlight-shell";

/// Runtime shell binary name on Windows.
pub const SHELL_BIN_WINDOWS: &str = "harbourlight-shell.exe";

/// GitHub Releases API endpoint returning the latest published release.
pub const LATEST_RELEASE_API_URL: &str =
    "https://api.github.com/repos/pilgrimagesoftware/Harbourlight/releases/latest";

/// Fallback web page for the latest Harbourlight GitHub release.
pub const LATEST_RELEASE_PAGE_URL: &str =
    "https://github.com/pilgrimagesoftware/Harbourlight/releases/latest";

/// Exact URL prefix allowed when opening release links externally.
pub const ALLOWED_RELEASE_PREFIX: &str =
    "https://github.com/pilgrimagesoftware/Harbourlight/releases";

/// Command shown to Homebrew cask users when an update is available.
pub const HOMEBREW_UPGRADE_CMD: &str = "brew upgrade --cask harbourlight";

/// Minimum interval between automatic background update checks (24 hours).
pub const UPDATE_CHECK_INTERVAL_SECS: u64 = 24 * 60 * 60;

/// Maximum accepted GitHub release JSON response size (1 MiB).
pub const MAX_RELEASE_JSON_BYTES: usize = 1024 * 1024;

/// Per-request HTTP timeout for update checks (seconds).
pub const UPDATE_REQUEST_TIMEOUT_SECS: u64 = 15;
