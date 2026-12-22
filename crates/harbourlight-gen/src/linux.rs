//! Linux portable app directory and freedesktop `.desktop` entry generation.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use harbourlight_config::CONFIG_FILE_NAME;

use crate::constants::{DESKTOP_ENTRY_VERSION, LINUX_ICON_FILE_STEM, SHELL_EXECUTABLE_NAME};
use crate::{
    CleanupDir, GenError, GenOptions, finalize_staging, install_blocklists, mark_executable,
    prepare_app,
};

fn install_linux_icon(icon_src: &Path, app_dir: &Path) -> Result<String, GenError> {
    if !icon_src.is_file() {
        return Err(GenError::IconNotFound(icon_src.to_path_buf()));
    }
    let ext = icon_src.extension()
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
pub fn render_desktop_entry(name: &str, exec_path: &Path, icon_path: Option<&Path>,
                            wm_class: &str)
                            -> String {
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
    let desktop = render_desktop_entry(&app.config.name,
                                       &abs_exec,
                                       abs_icon.as_deref(),
                                       &app.bundle_id);
    fs::write(app.staging_path.join(format!("{}.desktop", app.bundle_id)),
              desktop)?;

    finalize_staging(cleanup, &app.staging_path, &app.final_path)
}
