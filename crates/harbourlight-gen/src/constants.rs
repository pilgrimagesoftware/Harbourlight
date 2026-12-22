/// Executable name expected inside `Contents/MacOS/` and Linux app folders.
pub const SHELL_EXECUTABLE_NAME: &str = "harbourlight-shell";

/// Executable name expected inside Windows app folders.
pub const WINDOWS_SHELL_EXECUTABLE_NAME: &str = "harbourlight-shell.exe";

/// Icon resource stem referenced by `CFBundleIconFile`.
pub const ICON_FILE_STEM: &str = "AppIcon";

/// Icon resource filename inside `Contents/Resources/`.
pub const ICON_FILE_NAME: &str = "AppIcon.icns";

/// Icon resource filename stem inside Linux app folders.
pub const LINUX_ICON_FILE_STEM: &str = "icon";

/// Icon resource filename inside Windows app folders.
pub const WINDOWS_ICON_FILE_NAME: &str = "icon.ico";

/// Desktop Entry specification version written into Linux `.desktop` files.
pub const DESKTOP_ENTRY_VERSION: &str = "1.5";

/// Prefix for generated reverse-DNS bundle identifiers.
pub const BUNDLE_ID_PREFIX: &str = "app.harbourlight.generated";

/// Minimum macOS version required for `WKWebsiteDataStore` profile isolation.
pub const MIN_MACOS_VERSION: &str = "14.0";

/// Default bundle version written into `Info.plist`.
pub const DEFAULT_BUNDLE_VERSION: &str = "0.1.0";

/// Fallback `.app` bundle name when the supplied name has no usable characters.
pub const FALLBACK_APP_NAME: &str = "Harbourlight App";

/// Fallback slug when deriving a bundle identifier with no ASCII alphanumerics.
pub const FALLBACK_BUNDLE_SLUG: &str = "app";
