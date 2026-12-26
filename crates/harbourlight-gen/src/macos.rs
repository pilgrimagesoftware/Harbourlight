//! macOS `.app` bundle generation (`Info.plist`, `.icns`, ad-hoc signing).

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
#[cfg(target_os = "macos")]
use std::process::Command;

use harbourlight_config::CONFIG_FILE_NAME;
#[cfg(target_os = "macos")]
use uuid::Uuid;

use crate::constants::{
    DEFAULT_BUNDLE_VERSION, ICON_FILE_NAME, ICON_FILE_STEM, MIN_MACOS_VERSION,
    SHELL_EXECUTABLE_NAME,
};
#[cfg(target_os = "macos")]
use crate::run_command;
use crate::{
    CleanupDir, GenError, GenOptions, finalize_staging, install_blocklists, mark_executable,
    prepare_app,
};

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
        format!("  <key>CFBundleIconFile</key>\n  <string>{}</string>\n",
                xml_escape(ICON_FILE_STEM))
    }
    else {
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
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleExecutable</key>
  <string>{SHELL_EXECUTABLE_NAME}</string>
{icon_entry}  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>{DEFAULT_BUNDLE_VERSION}</string>
  <key>CFBundleVersion</key>
  <string>{DEFAULT_BUNDLE_VERSION}</string>
  <key>CSResourcesFileMapped</key>
  <true/>
  <key>LSMinimumSystemVersion</key>
  <string>{MIN_MACOS_VERSION}</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
"#
    )
}

fn install_icon(icon_src: &Path, resources_dir: &Path) -> Result<(), GenError> {
    if !icon_src.is_file() {
        return Err(GenError::IconNotFound(icon_src.to_path_buf()));
    }
    let dest = resources_dir.join(ICON_FILE_NAME);
    let ext = icon_src.extension()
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
    let iconset_dir =
        std::env::temp_dir().join(format!("hl-iconset-{}-{}", std::process::id(), Uuid::new_v4()));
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

#[cfg(target_os = "macos")]
fn register_with_launch_services(app_path: &Path) {
    const LSREGISTER: &str = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
    let _ = Command::new(LSREGISTER).args(["-f"]).arg(app_path).output();
}

#[cfg(not(target_os = "macos"))]
fn register_with_launch_services(_app_path: &Path) {}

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
    }
    else {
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

    let final_path = finalize_staging(cleanup, &app.staging_path, &app.final_path)?;
    if opts.sign {
        register_with_launch_services(&final_path);
    }
    Ok(final_path)
}
