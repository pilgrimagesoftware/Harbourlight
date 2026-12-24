//! Tauri IPC commands backing the Harbourlight launcher UI.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use harbourlight_gen::{GenOptions, TargetPlatform, derive_bundle_id, generate_app};
use tauri::{AppHandle, Manager};
use url::Url;
use uuid::Uuid;

use crate::registry::{
    AppEntry, AppSummary, RegistryError, default_apps_dir, generated_app_executable, load_registry,
    locate_shell_binary, registry_path, save_registry,
};

fn resolve_registry_path(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = app.path().data_dir().map_err(|e| e.to_string())?;
    Ok(registry_path(&data_dir))
}

fn resolve_default_apps_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = app.path().data_dir().map_err(|e| e.to_string())?;
    let home_dir = app.path().home_dir().ok();
    Ok(default_apps_dir(&data_dir, home_dir.as_deref()))
}

fn resolve_shell_binary() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_dir = exe.parent()
                     .ok_or("launcher executable has no parent directory")?;
    locate_shell_binary(exe_dir).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn default_output_dir(app: AppHandle) -> Result<String, String> {
    Ok(resolve_default_apps_dir(&app)?.to_string_lossy()
                                      .into_owned())
}

#[tauri::command]
pub fn list_apps(app: AppHandle) -> Result<Vec<AppSummary>, String> {
    let path = resolve_registry_path(&app)?;
    let entries = load_registry(&path).map_err(|e| e.to_string())?;
    Ok(entries.into_iter().map(AppEntry::into_summary).collect())
}

#[tauri::command]
pub fn create_app(app: AppHandle, name: String, url: String, icon_path: Option<String>)
                  -> Result<AppSummary, String> {
    let parsed_url = Url::parse(url.trim()).map_err(|e| format!("Invalid URL: {e}"))?;
    let shell_bin = resolve_shell_binary()?;
    let output_dir = resolve_default_apps_dir(&app)?;
    let profile_id = Uuid::new_v4();
    let bundle_id = derive_bundle_id(&name);
    let icon = icon_path.map(|p| p.trim().to_owned())
                        .filter(|p| !p.is_empty())
                        .map(PathBuf::from);

    let opts = GenOptions { name: name.trim().to_owned(),
                            url: parsed_url.clone(),
                            shell_bin,
                            output_dir,
                            icon,
                            blocklists: None,
                            bundle_id: Some(bundle_id.clone()),
                            profile_id: Some(profile_id),
                            sign: cfg!(target_os = "macos"),
                            overwrite: false };
    let app_path = generate_app(&opts, TargetPlatform::host()).map_err(|e| e.to_string())?;

    let entry = AppEntry { profile_id,
                           name: opts.name,
                           url: parsed_url,
                           bundle_id,
                           app_path };
    let reg_path = resolve_registry_path(&app)?;
    let mut entries = load_registry(&reg_path).map_err(|e| e.to_string())?;
    entries.push(entry.clone());
    entries.sort_by_key(|item| item.name.to_ascii_lowercase());
    save_registry(&reg_path, &entries).map_err(|e| e.to_string())?;

    Ok(entry.into_summary())
}

#[tauri::command]
pub fn launch_app(app: AppHandle, profile_id: String) -> Result<(), String> {
    let id = Uuid::parse_str(&profile_id).map_err(|e| format!("Invalid profile ID: {e}"))?;
    let reg_path = resolve_registry_path(&app)?;
    let entries = load_registry(&reg_path).map_err(|e| e.to_string())?;
    let entry = entries.into_iter()
                       .find(|item| item.profile_id == id)
                       .ok_or_else(|| RegistryError::NotFound(id).to_string())?;
    if !entry.app_path.exists() {
        return Err(format!("App no longer exists at {}", entry.app_path.display()));
    }

    if cfg!(target_os = "macos") {
        Command::new("open").arg("-n")
                            .arg(&entry.app_path)
                            .spawn()
                            .map_err(|e| format!("Failed to launch app: {e}"))?;
    }
    else {
        let exe = generated_app_executable(&entry.app_path);
        Command::new(exe).spawn()
                         .map_err(|e| format!("Failed to launch app: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn delete_app(app: AppHandle, profile_id: String) -> Result<(), String> {
    let id = Uuid::parse_str(&profile_id).map_err(|e| format!("Invalid profile ID: {e}"))?;
    let reg_path = resolve_registry_path(&app)?;
    let mut entries = load_registry(&reg_path).map_err(|e| e.to_string())?;
    let idx = entries.iter()
                     .position(|item| item.profile_id == id)
                     .ok_or_else(|| RegistryError::NotFound(id).to_string())?;
    let removed = entries.remove(idx);
    if removed.app_path.exists() {
        fs::remove_dir_all(&removed.app_path).map_err(|e| format!("Failed to remove app: {e}"))?;
    }
    save_registry(&reg_path, &entries).map_err(|e| e.to_string())?;
    Ok(())
}
