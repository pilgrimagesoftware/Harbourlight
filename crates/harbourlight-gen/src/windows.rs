//! Windows portable app directory and `.lnk` shortcut generation.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::process::Command;

use harbourlight_config::CONFIG_FILE_NAME;

use crate::constants::{WINDOWS_ICON_FILE_NAME, WINDOWS_SHELL_EXECUTABLE_NAME};
#[cfg(target_os = "windows")]
use crate::run_command;
use crate::{CleanupDir, GenError, GenOptions, finalize_staging, install_blocklists, prepare_app};

fn install_windows_icon(icon_src: &Path, app_dir: &Path) -> Result<String, GenError> {
    if !icon_src.is_file() {
        return Err(GenError::IconNotFound(icon_src.to_path_buf()));
    }
    let ext = icon_src.extension()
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

#[cfg(target_os = "windows")]
fn create_windows_shortcut(lnk_path: &Path, target_path: &Path, work_dir: &Path,
                           description: &str, icon_path: Option<&Path>)
                           -> Result<(), GenError> {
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
    }
    else {
        cmd.env("HL_ICON_PATH", "");
    }
    run_command(cmd, "powershell")
}

#[cfg(not(target_os = "windows"))]
fn create_windows_shortcut(_lnk_path: &Path, _target_path: &Path, _work_dir: &Path,
                           _description: &str, _icon_path: Option<&Path>)
                           -> Result<(), GenError> {
    eprintln!("harbourlight-gen: skipping .lnk shortcut creation on non-Windows host");
    Ok(())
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
    create_windows_shortcut(&lnk_path,
                            &abs_exec,
                            &abs_final,
                            &app.config.name,
                            abs_icon.as_deref())?;

    Ok(final_dir)
}
