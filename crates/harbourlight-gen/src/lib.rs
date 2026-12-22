//! Generate standalone Harbourlight app bundles and portable app folders for
//! macOS (`.app`), Linux (`.desktop`), and Windows (`.exe` + `.lnk`).

pub mod constants;

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(any(target_os = "macos", target_os = "windows"))]
use std::process::Command;

use harbourlight_config::{AppConfig, CONFIG_FILE_NAME, ConfigError};
use thiserror::Error;
use url::Url;
use uuid::Uuid;

use crate::constants::{
    BUNDLE_ID_PREFIX, DEFAULT_BUNDLE_VERSION, DESKTOP_ENTRY_VERSION, FALLBACK_APP_NAME,
    FALLBACK_BUNDLE_SLUG, ICON_FILE_NAME, ICON_FILE_STEM, LINUX_ICON_FILE_STEM, MIN_MACOS_VERSION,
    SHELL_EXECUTABLE_NAME, WINDOWS_ICON_FILE_NAME, WINDOWS_SHELL_EXECUTABLE_NAME,
};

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
        } else if cfg!(target_os = "linux") {
            Self::Linux
        } else {
            Self::Macos
        }
    }
}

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

#[cfg(any(target_os = "macos", target_os = "windows"))]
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

fn install_linux_icon(icon_src: &Path, app_dir: &Path) -> Result<String, GenError> {
    if !icon_src.is_file() {
        return Err(GenError::IconNotFound(icon_src.to_path_buf()));
    }
    let ext = icon_src
        .extension()
        .and_then(OsStr::to_str)
        .map(str::to_ascii_lowercase);
    let file_name = match ext.as_deref() {
        Some("png") => format!("{LINUX_ICON_FILE_STEM}.png"),
        Some("svg") => format!("{LINUX_ICON_FILE_STEM}.svg"),
        _ => return Err(GenError::UnsupportedIconFormat(icon_src.to_path_buf())),
    };
    fs::copy(icon_src, app_dir.join(&file_name))?;
    Ok(file_name)
}

fn install_windows_icon(icon_src: &Path, app_dir: &Path) -> Result<String, GenError> {
    if !icon_src.is_file() {
        return Err(GenError::IconNotFound(icon_src.to_path_buf()));
    }
    let ext = icon_src
        .extension()
        .and_then(OsStr::to_str)
        .map(str::to_ascii_lowercase);
    match ext.as_deref() {
        Some("ico") => {
            fs::copy(icon_src, app_dir.join(WINDOWS_ICON_FILE_NAME))?;
            Ok(WINDOWS_ICON_FILE_NAME.to_owned())
        }
        _ => Err(GenError::UnsupportedIconFormat(icon_src.to_path_buf())),
    }
}

/// Escape text for freedesktop Desktop Entry localestring values (`Name=`).
fn desktop_string_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

/// Quote an executable path for a freedesktop Desktop Entry `Exec=` value.
fn desktop_exec_quote(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('"');
    for ch in raw.chars() {
        match ch {
            '"' | '`' | '$' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            '%' => out.push_str("%%"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Render a freedesktop `.desktop` entry pointing at `exec_path`.
pub fn render_desktop_entry(
    name: &str,
    exec_path: &Path,
    icon_path: Option<&Path>,
    wm_class: &str,
) -> String {
    let escaped_name = desktop_string_escape(name);
    let quoted_exec = desktop_exec_quote(exec_path);
    let escaped_wm_class = desktop_string_escape(wm_class);
    let icon_line = match icon_path {
        Some(path) => format!("Icon={}\n", desktop_string_escape(&path.to_string_lossy())),
        None => String::new(),
    };
    format!(
        "[Desktop Entry]\n\
Type=Application\n\
Version={DESKTOP_ENTRY_VERSION}\n\
Name={escaped_name}\n\
Exec={quoted_exec}\n\
Terminal=false\n\
Categories=Network;WebBrowser;\n\
StartupWMClass={escaped_wm_class}\n\
{icon_line}"
    )
}

#[cfg(target_os = "windows")]
fn create_windows_shortcut(
    lnk_path: &Path,
    target_path: &Path,
    work_dir: &Path,
    description: &str,
    icon_path: Option<&Path>,
) -> Result<(), GenError> {
    let script = "\
$shell = New-Object -ComObject WScript.Shell; \
$shortcut = $shell.CreateShortcut($env:HL_LNK_PATH); \
$shortcut.TargetPath = $env:HL_TARGET_PATH; \
$shortcut.WorkingDirectory = $env:HL_WORK_DIR; \
$shortcut.Description = $env:HL_DESC; \
if ($env:HL_ICON_PATH) { $shortcut.IconLocation = $env:HL_ICON_PATH }; \
$shortcut.Save()";
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("HL_LNK_PATH", lnk_path)
        .env("HL_TARGET_PATH", target_path)
        .env("HL_WORK_DIR", work_dir)
        .env("HL_DESC", description);
    if let Some(icon) = icon_path {
        cmd.env("HL_ICON_PATH", icon);
    } else {
        cmd.env("HL_ICON_PATH", "");
    }
    run_command(cmd, "powershell")
}

#[cfg(not(target_os = "windows"))]
fn create_windows_shortcut(
    _lnk_path: &Path,
    _target_path: &Path,
    _work_dir: &Path,
    _description: &str,
    _icon_path: Option<&Path>,
) -> Result<(), GenError> {
    eprintln!("harbourlight-gen: skipping .lnk shortcut creation on non-Windows host");
    Ok(())
}

struct PreparedApp {
    config: AppConfig,
    config_json: String,
    bundle_id: String,
    app_name: String,
    blocklist_files: Vec<PathBuf>,
    final_path: PathBuf,
    staging_path: PathBuf,
}

fn prepare_app(opts: &GenOptions, suffix: &str) -> Result<PreparedApp, GenError> {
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
    let final_path = opts.output_dir.join(format!("{app_name}{suffix}"));
    if final_path.exists() && !opts.overwrite {
        return Err(GenError::OutputExists(final_path));
    }

    let staging_path = opts
        .output_dir
        .join(format!(".{app_name}.tmp-{}{suffix}", Uuid::new_v4()));
    Ok(PreparedApp {
        config,
        config_json,
        bundle_id,
        app_name,
        blocklist_files,
        final_path,
        staging_path,
    })
}

fn finalize_staging(
    mut cleanup: CleanupDir,
    staging: &Path,
    final_path: &Path,
) -> Result<PathBuf, GenError> {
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

/// Build a standalone macOS `.app` bundle and return its path.
pub fn generate_macos_bundle(opts: &GenOptions) -> Result<PathBuf, GenError> {
    let app = prepare_app(opts, ".app")?;
    let cleanup = CleanupDir::new(app.staging_path.clone());

    let contents_dir = app.staging_path.join("Contents");
    let macos_dir = contents_dir.join("MacOS");
    let resources_dir = contents_dir.join("Resources");
    fs::create_dir_all(&macos_dir)?;
    fs::create_dir_all(&resources_dir)?;

    let exe_dest = macos_dir.join(SHELL_EXECUTABLE_NAME);
    fs::copy(&opts.shell_bin, &exe_dest)?;
    mark_executable(&exe_dest)?;

    fs::write(resources_dir.join(CONFIG_FILE_NAME), &app.config_json)?;

    let has_icon = if let Some(icon) = opts.icon.as_deref() {
        install_icon(icon, &resources_dir)?;
        true
    } else {
        false
    };

    if !app.blocklist_files.is_empty() {
        install_blocklists(&app.blocklist_files, &resources_dir)?;
    }

    let plist = render_info_plist(&app.config.name, &app.bundle_id, has_icon);
    fs::write(contents_dir.join("Info.plist"), plist)?;

    if opts.sign {
        adhoc_sign(&app.staging_path)?;
    }

    finalize_staging(cleanup, &app.staging_path, &app.final_path)
}

/// Build a standalone Linux portable app directory with a freedesktop
/// `.desktop` launcher entry and return the directory path.
pub fn generate_linux_app(opts: &GenOptions) -> Result<PathBuf, GenError> {
    let app = prepare_app(opts, "")?;
    let cleanup = CleanupDir::new(app.staging_path.clone());
    fs::create_dir_all(&app.staging_path)?;

    let exe_dest = app.staging_path.join(SHELL_EXECUTABLE_NAME);
    fs::copy(&opts.shell_bin, &exe_dest)?;
    mark_executable(&exe_dest)?;

    fs::write(app.staging_path.join(CONFIG_FILE_NAME), &app.config_json)?;

    let icon_name = match opts.icon.as_deref() {
        Some(icon) => Some(install_linux_icon(icon, &app.staging_path)?),
        None => None,
    };

    if !app.blocklist_files.is_empty() {
        install_blocklists(&app.blocklist_files, &app.staging_path)?;
    }

    let abs_out = fs::canonicalize(&opts.output_dir).unwrap_or_else(|_| opts.output_dir.clone());
    let abs_final = abs_out.join(&app.app_name);
    let abs_exec = abs_final.join(SHELL_EXECUTABLE_NAME);
    let abs_icon = icon_name.as_deref().map(|name| abs_final.join(name));
    let desktop = render_desktop_entry(
        &app.config.name,
        &abs_exec,
        abs_icon.as_deref(),
        &app.bundle_id,
    );
    fs::write(
        app.staging_path.join(format!("{}.desktop", app.bundle_id)),
        desktop,
    )?;

    finalize_staging(cleanup, &app.staging_path, &app.final_path)
}

/// Build a standalone Windows portable app directory and, on Windows hosts,
/// create `<Name>.lnk` pointing at `harbourlight-shell.exe`.
pub fn generate_windows_app(opts: &GenOptions) -> Result<PathBuf, GenError> {
    let app = prepare_app(opts, "")?;
    let cleanup = CleanupDir::new(app.staging_path.clone());
    fs::create_dir_all(&app.staging_path)?;

    let exe_dest = app.staging_path.join(WINDOWS_SHELL_EXECUTABLE_NAME);
    fs::copy(&opts.shell_bin, &exe_dest)?;

    fs::write(app.staging_path.join(CONFIG_FILE_NAME), &app.config_json)?;

    let icon_name = match opts.icon.as_deref() {
        Some(icon) => Some(install_windows_icon(icon, &app.staging_path)?),
        None => None,
    };

    if !app.blocklist_files.is_empty() {
        install_blocklists(&app.blocklist_files, &app.staging_path)?;
    }

    let final_dir = finalize_staging(cleanup, &app.staging_path, &app.final_path)?;

    let abs_final = fs::canonicalize(&final_dir).unwrap_or_else(|_| final_dir.clone());
    let abs_exec = abs_final.join(WINDOWS_SHELL_EXECUTABLE_NAME);
    let abs_icon = icon_name.as_deref().map(|name| abs_final.join(name));
    let lnk_path = abs_final.join(format!("{}.lnk", app.app_name));
    create_windows_shortcut(
        &lnk_path,
        &abs_exec,
        &abs_final,
        &app.config.name,
        abs_icon.as_deref(),
    )?;

    Ok(final_dir)
}
