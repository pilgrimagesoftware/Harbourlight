/// Executable name expected inside `Contents/MacOS/`.
pub const SHELL_EXECUTABLE_NAME: &str = "harbourlight-shell";

/// Icon resource stem referenced by `CFBundleIconFile`.
pub const ICON_FILE_STEM: &str = "AppIcon";

/// Icon resource filename inside `Contents/Resources/`.
pub const ICON_FILE_NAME: &str = "AppIcon.icns";

/// Prefix for generated reverse-DNS bundle identifiers.
pub const BUNDLE_ID_PREFIX: &str = "app.harbourlight.generated";

/// Minimum macOS version required for `WKWebsiteDataStore` profile isolation.
pub const MIN_MACOS_VERSION: &str = "14.0";

/// Default bundle version written into `Info.plist`.
pub const DEFAULT_BUNDLE_VERSION: &str = "0.0.0";

/// Fallback `.app` bundle name when the supplied name has no usable characters.
pub const FALLBACK_APP_NAME: &str = "Harbourlight App";

/// Fallback slug when deriving a bundle identifier with no ASCII alphanumerics.
pub const FALLBACK_BUNDLE_SLUG: &str = "app";
