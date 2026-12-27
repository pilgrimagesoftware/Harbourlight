//! Optional site favicon fetching for newly created web apps.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::process::Command;
use std::time::Duration;

use thiserror::Error;
use url::Url;
use uuid::Uuid;

/// Maximum HTML bytes read when searching for `<link rel="icon">` tags (512
/// KiB).
pub const MAX_HTML_BYTES: usize = 512 * 1024;

/// Maximum accepted favicon download size (2 MiB).
pub const MAX_FAVICON_BYTES: usize = 2 * 1024 * 1024;

/// Per-request timeout when fetching a site's favicon (seconds).
pub const FAVICON_TIMEOUT_SECS: u64 = 10;

/// Detected raster/vector icon format determined strictly from magic bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconFormat {
    Png,
    Ico,
    Svg,
}

impl IconFormat {
    /// File extension corresponding to this detected format.
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Ico => "ico",
            Self::Svg => "svg",
        }
    }
}

/// Temporary icon file removed automatically when dropped.
#[derive(Debug)]
pub struct FaviconFile {
    path: PathBuf,
}

impl FaviconFile {
    /// Copy an existing icon file into a temporary file cleaned up on drop.
    pub fn copy_from(src: &Path) -> Result<Self, std::io::Error> {
        let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("bin");
        let dest = std::env::temp_dir().join(format!("hl-icon-keep-{}.{ext}", Uuid::new_v4()));
        fs::copy(src, &dest)?;
        Ok(Self { path: dest })
    }

    /// Path to the downloaded (and converted, if needed) icon file on disk.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for FaviconFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

#[derive(Debug, Error)]
pub enum FaviconError {
    #[error("only http and https URLs support favicon fetching")]
    UnsupportedScheme,
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("no supported favicon found for {0}")]
    NotFound(String),
}

/// Inspect file header bytes to detect PNG, ICO, or SVG format.
pub fn detect_icon_format(bytes: &[u8]) -> Option<IconFormat> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some(IconFormat::Png);
    }
    if bytes.len() >= 6 && bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        return Some(IconFormat::Ico);
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        let trimmed = text.trim_start();
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("<svg") || (lower.starts_with("<?xml") && lower.contains("<svg")) {
            return Some(IconFormat::Svg);
        }
    }
    None
}

fn parse_attr(tag: &str, name: &str) -> Option<String> {
    let lower_tag = tag.to_ascii_lowercase();
    let mut search_from = 0;
    while let Some(rel_idx) = lower_tag[search_from..].find(name) {
        let idx = search_from + rel_idx;
        let prev_ok = idx == 0
                      || tag.as_bytes()[idx - 1].is_ascii_whitespace()
                      || tag.as_bytes()[idx - 1] == b'<';
        let after = idx + name.len();
        if !prev_ok || after >= tag.len() {
            search_from = after;
            continue;
        }
        let rest = tag[after..].trim_start();
        let Some(after_eq) = rest.strip_prefix('=')
        else {
            search_from = after;
            continue;
        };
        let val_start = after_eq.trim_start();
        let value = if let Some(stripped) = val_start.strip_prefix('"') {
            stripped.split('"').next()?
        }
        else if let Some(stripped) = val_start.strip_prefix('\'') {
            stripped.split('\'').next()?
        }
        else {
            val_start.split(|c: char| c.is_ascii_whitespace() || c == '>' || c == '/')
                     .next()?
        };
        let cleaned = value.trim();
        if !cleaned.is_empty() {
            return Some(cleaned.to_owned());
        }
        search_from = after;
    }
    None
}

fn parse_max_size(sizes: Option<&str>) -> u32 {
    let Some(raw) = sizes
    else {
        return 0;
    };
    raw.split_ascii_whitespace()
       .filter_map(|token| {
           let (w, h) = token.split_once('x').or_else(|| token.split_once('X'))?;
           Some(w.parse::<u32>().ok()?.max(h.parse::<u32>().ok()?))
       })
       .max()
       .unwrap_or(0)
}

fn push_unique(list: &mut Vec<Url>, url: Url) {
    if !list.contains(&url) {
        list.push(url);
    }
}

fn is_allowed_icon_url(candidate: &Url, base: &Url) -> bool {
    match candidate.scheme() {
        "https" => candidate.host_str().is_some(),
        "http" => base.scheme() == "http" && candidate.host_str().is_some(),
        _ => false,
    }
}

/// Extract ranked favicon candidate URLs from `html` plus standard origin
/// fallbacks (`/apple-touch-icon.png` and `/favicon.ico`).
pub fn extract_icon_candidates(html: &str, base_url: &Url) -> Vec<Url> {
    let head = match html.to_ascii_lowercase().find("</head>") {
        Some(end) => &html[..end],
        None => html,
    };

    let mut ranked: Vec<(u8, u32, Url)> = Vec::new();
    let lower_head = head.to_ascii_lowercase();
    let mut cursor = 0;

    while let Some(offset) = lower_head[cursor..].find("<link") {
        let start = cursor + offset;
        let next_byte = head.as_bytes().get(start + 5).copied();
        if !next_byte.is_some_and(|b| b.is_ascii_whitespace()) {
            cursor = start + 5;
            continue;
        }
        let Some(end_offset) = head[start..].find('>')
        else {
            break;
        };
        let tag = &head[start..=start + end_offset];
        cursor = start + end_offset + 1;

        let Some(rel_raw) = parse_attr(tag, "rel")
        else {
            continue;
        };
        let rel = rel_raw.to_ascii_lowercase();
        let is_apple = rel.split_ascii_whitespace()
                          .any(|token| token.starts_with("apple-touch-icon"));
        let is_icon = rel.split_ascii_whitespace().any(|token| token == "icon");
        if !is_apple && !is_icon {
            continue;
        }
        let Some(href) = parse_attr(tag, "href")
        else {
            continue;
        };
        let Ok(resolved) = base_url.join(&href)
        else {
            continue;
        };
        if !is_allowed_icon_url(&resolved, base_url) {
            continue;
        }

        let mime = parse_attr(tag, "type").map(|t| t.to_ascii_lowercase())
                                          .unwrap_or_default();
        let path_lower = resolved.path().to_ascii_lowercase();
        let is_png = mime.contains("png") || path_lower.ends_with(".png");
        let is_svg = mime.contains("svg") || path_lower.ends_with(".svg");
        let max_size = parse_max_size(parse_attr(tag, "sizes").as_deref());

        let priority = if is_apple {
            0
        }
        else if is_png {
            1
        }
        else if is_svg {
            if cfg!(target_os = "linux") { 0 } else { 3 }
        }
        else {
            2
        };
        ranked.push((priority, max_size, resolved));
    }

    ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)));

    let mut out = Vec::new();
    for (_, _, url) in ranked {
        push_unique(&mut out, url);
    }

    if let Ok(origin) = base_url.join("/") {
        if !cfg!(target_os = "windows")
           && let Ok(apple) = origin.join("apple-touch-icon.png")
           && is_allowed_icon_url(&apple, base_url)
        {
            push_unique(&mut out, apple);
        }
        if let Ok(ico) = origin.join("favicon.ico")
           && is_allowed_icon_url(&ico, base_url)
        {
            push_unique(&mut out, ico);
        }
    }

    out
}

fn read_bounded(reader: impl Read, limit: usize) -> Option<Vec<u8>> {
    let mut buf = Vec::new();
    let max_read = (limit as u64).saturating_add(1);
    reader.take(max_read).read_to_end(&mut buf).ok()?;
    if buf.len() > limit {
        return None;
    }
    Some(buf)
}

fn write_temp_icon(bytes: &[u8], ext: &str) -> Result<FaviconFile, std::io::Error> {
    let path = std::env::temp_dir().join(format!("hl-favicon-{}.{ext}", Uuid::new_v4()));
    fs::write(&path, bytes)?;
    Ok(FaviconFile { path })
}

#[cfg(target_os = "macos")]
fn convert_ico_to_png(ico: &FaviconFile) -> Option<FaviconFile> {
    let png_path = std::env::temp_dir().join(format!("hl-favicon-{}.png", Uuid::new_v4()));
    let status = Command::new("sips").args(["-s", "format", "png"])
                                     .arg(ico.path())
                                     .arg("--out")
                                     .arg(&png_path)
                                     .output()
                                     .ok()?;
    if status.status.success() && png_path.is_file() {
        Some(FaviconFile { path: png_path })
    }
    else {
        let _ = fs::remove_file(&png_path);
        None
    }
}

fn save_for_host(bytes: &[u8], format: IconFormat) -> Option<FaviconFile> {
    #[cfg(target_os = "macos")]
    {
        match format {
            IconFormat::Png => write_temp_icon(bytes, "png").ok(),
            IconFormat::Ico => {
                let ico = write_temp_icon(bytes, "ico").ok()?;
                convert_ico_to_png(&ico)
            }
            IconFormat::Svg => None,
        }
    }
    #[cfg(target_os = "linux")]
    {
        match format {
            IconFormat::Png => write_temp_icon(bytes, "png").ok(),
            IconFormat::Svg => write_temp_icon(bytes, "svg").ok(),
            IconFormat::Ico => None,
        }
    }
    #[cfg(target_os = "windows")]
    {
        match format {
            IconFormat::Ico => write_temp_icon(bytes, "ico").ok(),
            IconFormat::Png | IconFormat::Svg => None,
        }
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = (bytes, format);
        None
    }
}

/// Temp copy of the icon inside `app_path`, or the default icon when the
/// bundle has none.
pub fn preserved_or_default_icon(app_path: &Path) -> Result<FaviconFile, String> {
    match crate::registry::existing_bundle_icon(app_path) {
        Some(existing) => FaviconFile::copy_from(&existing)
            .map_err(|e| format!("Failed to preserve existing icon: {e}")),
        None => default_icon_file(),
    }
}

/// [`default_app_icon`] with the error rendered for the UI.
pub fn default_icon_file() -> Result<FaviconFile, String> {
    default_app_icon().map_err(|e| format!("Failed to load default icon: {e}"))
}

/// Write Harbourlight's bundled default app icon to a temporary file cleaned
/// up automatically when dropped.
pub fn default_app_icon() -> Result<FaviconFile, std::io::Error> {
    #[cfg(target_os = "macos")]
    let (bytes, ext) = (include_bytes!("../icons/icon.icns").as_slice(), "icns");
    #[cfg(target_os = "windows")]
    let (bytes, ext) = (include_bytes!("../icons/icon.ico").as_slice(), "ico");
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let (bytes, ext) = (include_bytes!("../icons/icon.png").as_slice(), "png");
    let path = std::env::temp_dir().join(format!("hl-default-icon-{}.{ext}", Uuid::new_v4()));
    fs::write(&path, bytes)?;
    Ok(FaviconFile { path })
}

/// Fetch the best supported favicon for `site_url` into a temporary file that
/// cleans itself up when dropped.
pub fn fetch_site_favicon(site_url: &Url) -> Result<FaviconFile, FaviconError> {
    if !matches!(site_url.scheme(), "http" | "https") {
        return Err(FaviconError::UnsupportedScheme);
    }

    let client =
        reqwest::blocking::Client::builder().timeout(Duration::from_secs(FAVICON_TIMEOUT_SECS))
                                            .user_agent(concat!("Harbourlight/",
                                                                env!("CARGO_PKG_VERSION")))
                                            .build()?;

    let html = client.get(site_url.clone())
                     .send()
                     .ok()
                     .and_then(|resp| {
                         if !resp.status().is_success() {
                             return None;
                         }
                         read_bounded(resp, MAX_HTML_BYTES)
                     })
                     .and_then(|bytes| String::from_utf8(bytes).ok())
                     .unwrap_or_default();

    let candidates = extract_icon_candidates(&html, site_url);
    for candidate in candidates {
        let Ok(resp) = client.get(candidate).send()
        else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        let Some(bytes) = read_bounded(resp, MAX_FAVICON_BYTES)
        else {
            continue;
        };
        let Some(format) = detect_icon_format(&bytes)
        else {
            continue;
        };
        if let Some(saved) = save_for_host(&bytes, format) {
            return Ok(saved);
        }
    }

    Err(FaviconError::NotFound(site_url.to_string()))
}
