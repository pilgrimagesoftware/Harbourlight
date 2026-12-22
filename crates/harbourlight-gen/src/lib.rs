//! Generate standalone macOS `.app` bundles from the prebuilt Harbourlight
//! runtime shell.

pub mod constants;

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::process::Command;

use harbourlight_config::{AppConfig, CONFIG_FILE_NAME, ConfigError};
use thiserror::Error;
use url::Url;
use uuid::Uuid;

use crate::constants::{
    BUNDLE_ID_PREFIX, DEFAULT_BUNDLE_VERSION, FALLBACK_APP_NAME, FALLBACK_BUNDLE_SLUG,
    ICON_FILE_NAME, ICON_FILE_STEM, MIN_MACOS_VERSION, SHELL_EXECUTABLE_NAME,
};

/// Inputs for generating a standalone macOS `.app` bundle.
#[derive(Debug, Clone)]
pub struct GenOptions {
    pub name: String,
    pub url: Url,
    pub shell_bin: PathBuf,
    pub output_dir: PathBuf,
    pub icon: Option<PathBuf>,
    pub blocklists: Option<PathBuf>,
    pub bundle_id: Option<String>,
    pub profile_id: Option<Uuid>,
    pub sign: bool,
    pub overwrite: bool,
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

struct CleanupDir {
    path: PathBuf,
    armed: bool,
}

impl CleanupDir {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn disarm(&mut self) {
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

/// Derive a reverse-DNS bundle identifier from a human-readable app name.
pub fn derive_bundle_id(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !slug.is_empty() && !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let slug = slug.trim_matches('-');
    let slug = if slug.is_empty() {
        FALLBACK_BUNDLE_SLUG
    } else {
        slug
    };
    format!("{BUNDLE_ID_PREFIX}.{slug}")
}

/// Sanitize an app name for use as a `.app` bundle directory stem.
pub fn sanitize_app_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .filter(|ch| !matches!(ch, '/' | '\\' | ':' | '\0'))
        .filter(|ch| !ch.is_control())
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        FALLBACK_APP_NAME.to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Escape text for inclusion in XML plist string values.
fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

/// Render the bundle's `Contents/Info.plist`.
pub fn render_info_plist(name: &str, bundle_id: &str, has_icon: bool) -> String {
    let escaped_name = xml_escape(name);
    let escaped_id = xml_escape(bundle_id);
    let icon_entry = if has_icon {
        format!(
            "  <key>CFBundleIconFile</key>\n  <string>{}</string>\n",
            xml_escape(ICON_FILE_STEM)
        )
    } else {
        String::new()
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>{escaped_name}</string>
  <key>CFBundleDisplayName</key>
  <string>{escaped_name}</string>
  <key>CFBundleIdentifier</key>
  <string>{escaped_id}</string>
  <key>CFBundleExecutable</key>
  <string>{SHELL_EXECUTABLE_NAME}</string>
{icon_entry}  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>{DEFAULT_BUNDLE_VERSION}</string>
  <key>CFBundleVersion</key>
  <string>{DEFAULT_BUNDLE_VERSION}</string>
  <key>LSMinimumSystemVersion</key>
  <string>{MIN_MACOS_VERSION}</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
"#
    )
}

fn validate_bundle_id(bundle_id: &str) -> Result<(), GenError> {
    let trimmed = bundle_id.trim();
    if trimmed.is_empty()
        || !trimmed
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_'))
    {
        return Err(GenError::InvalidBundleId(bundle_id.to_owned()));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn run_command(mut cmd: Command, label: &str) -> Result<(), GenError> {
    let output = cmd.output()?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_owned();
    Err(GenError::CommandFailed {
        command: label.to_owned(),
        stderr,
    })
}

fn install_icon(icon_src: &Path, resources_dir: &Path) -> Result<(), GenError> {
    if !icon_src.is_file() {
        return Err(GenError::IconNotFound(icon_src.to_path_buf()));
    }
    let dest = resources_dir.join(ICON_FILE_NAME);
    let ext = icon_src
        .extension()
        .and_then(OsStr::to_str)
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("icns") => {
            fs::copy(icon_src, dest)?;
            Ok(())
        }
        Some("png") => convert_png_to_icns(icon_src, &dest),
        _ => Err(GenError::UnsupportedIconFormat(icon_src.to_path_buf())),
    }
}

#[cfg(target_os = "macos")]
fn convert_png_to_icns(src: &Path, dest: &Path) -> Result<(), GenError> {
    let iconset_dir = std::env::temp_dir().join(format!(
        "hl-iconset-{}-{}",
        std::process::id(),
        Uuid::new_v4()
    ));
    let iconset_dir = iconset_dir.with_extension("iconset");
    fs::create_dir_all(&iconset_dir)?;
    let _cleanup = CleanupDir::new(iconset_dir.clone());

    for size in [16_u32, 32, 128, 256, 512] {
        let out_name = format!("icon_{size}x{size}.png");
        let mut cmd = Command::new("sips");
        cmd.args(["-z", &size.to_string(), &size.to_string()])
            .arg(src)
            .arg("--out")
            .arg(iconset_dir.join(out_name));
        run_command(cmd, "sips")?;

        if size <= 256 {
            let dbl = size * 2;
            let out_name = format!("icon_{size}x{size}@2x.png");
            let mut cmd = Command::new("sips");
            cmd.args(["-z", &dbl.to_string(), &dbl.to_string()])
                .arg(src)
                .arg("--out")
                .arg(iconset_dir.join(out_name));
            run_command(cmd, "sips")?;
        }
    }

    let mut cmd = Command::new("iconutil");
    cmd.args(["-c", "icns"])
        .arg(&iconset_dir)
        .arg("-o")
        .arg(dest);
    run_command(cmd, "iconutil")
}

#[cfg(not(target_os = "macos"))]
fn convert_png_to_icns(_src: &Path, _dest: &Path) -> Result<(), GenError> {
    Err(GenError::IconConversionUnsupported)
}

#[cfg(target_os = "macos")]
fn adhoc_sign(app_path: &Path) -> Result<(), GenError> {
    let mut cmd = Command::new("codesign");
    cmd.args(["--force", "--deep", "--sign", "-"]).arg(app_path);
    run_command(cmd, "codesign")
}

#[cfg(not(target_os = "macos"))]
fn adhoc_sign(_app_path: &Path) -> Result<(), GenError> {
    Err(GenError::SigningUnsupported)
}

#[cfg(unix)]
fn mark_executable(path: &Path) -> Result<(), std::io::Error> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_mode(perms.mode() | 0o755);
    fs::set_permissions(path, perms)
}

#[cfg(not(unix))]
fn mark_executable(_path: &Path) -> Result<(), std::io::Error> {
    Ok(())
}

fn collect_blocklists(src_dir: &Path) -> Result<Vec<PathBuf>, GenError> {
    if !src_dir.is_dir() {
        return Err(GenError::BlocklistsNotFound(src_dir.to_path_buf()));
    }
    let mut files: Vec<PathBuf> = fs::read_dir(src_dir)?
        .filter_map(Result::ok)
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

fn install_blocklists(files: &[PathBuf], resources_dir: &Path) -> Result<(), GenError> {
    let dest_dir = resources_dir.join("blocklists");
    fs::create_dir_all(&dest_dir)?;
    for src in files {
        if let Some(name) = src.file_name() {
            fs::copy(src, dest_dir.join(name))?;
        }
    }
    Ok(())
}

/// Build a standalone macOS `.app` bundle and return its path.
pub fn generate_macos_bundle(opts: &GenOptions) -> Result<PathBuf, GenError> {
    let config = AppConfig {
        name: opts.name.clone(),
        url: opts.url.clone(),
        profile_id: opts.profile_id.unwrap_or_else(Uuid::new_v4),
    };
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

    let bundle_id = opts
        .bundle_id
        .clone()
        .unwrap_or_else(|| derive_bundle_id(&config.name));
    validate_bundle_id(&bundle_id)?;

    fs::create_dir_all(&opts.output_dir)?;
    let app_name = sanitize_app_file_name(&config.name);
    let final_path = opts.output_dir.join(format!("{app_name}.app"));
    if final_path.exists() && !opts.overwrite {
        return Err(GenError::OutputExists(final_path));
    }

    let staging_path = opts
        .output_dir
        .join(format!(".{app_name}.tmp-{}.app", Uuid::new_v4()));
    let mut cleanup = CleanupDir::new(staging_path.clone());

    let contents_dir = staging_path.join("Contents");
    let macos_dir = contents_dir.join("MacOS");
    let resources_dir = contents_dir.join("Resources");
    fs::create_dir_all(&macos_dir)?;
    fs::create_dir_all(&resources_dir)?;

    let exe_dest = macos_dir.join(SHELL_EXECUTABLE_NAME);
    fs::copy(&opts.shell_bin, &exe_dest)?;
    mark_executable(&exe_dest)?;

    fs::write(resources_dir.join(CONFIG_FILE_NAME), config_json)?;

    let has_icon = if let Some(icon) = opts.icon.as_deref() {
        install_icon(icon, &resources_dir)?;
        true
    } else {
        false
    };

    if !blocklist_files.is_empty() {
        install_blocklists(&blocklist_files, &resources_dir)?;
    }

    let plist = render_info_plist(&config.name, &bundle_id, has_icon);
    fs::write(contents_dir.join("Info.plist"), plist)?;

    if opts.sign {
        adhoc_sign(&staging_path)?;
    }

    if final_path.exists() {
        fs::remove_dir_all(&final_path)?;
    }
    fs::rename(&staging_path, &final_path)?;
    cleanup.disarm();

    Ok(final_path)
}
