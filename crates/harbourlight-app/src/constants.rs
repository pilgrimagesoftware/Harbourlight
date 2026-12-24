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
