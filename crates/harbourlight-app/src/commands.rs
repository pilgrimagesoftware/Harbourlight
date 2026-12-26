//! Tauri IPC commands backing the Harbourlight launcher UI.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use harbourlight_config::Theme;
use harbourlight_gen::{GenOptions, TargetPlatform, derive_bundle_id, generate_app};
use tauri::{AppHandle, Manager};
use url::Url;
use uuid::Uuid;

use crate::favicon::{FaviconFile, default_app_icon, fetch_site_favicon};
use crate::issue_report::{
    ISSUE_REPO_SLUG, IssueKind, IssueReportContext, IssueReportResult, current_diagnostics,
    is_gh_ready, open_issue_url as open_issue_url_impl,
    submit_issue_report as submit_issue_report_impl,
};
use crate::lock::RegistryLock;
use crate::outdated::{
    RebuildContext, RebuildOutcome, file_sha256, planned_app_path, rebuild_entry,
};
use crate::presets::{self, AppPreset};
use crate::registry::{
    AppEntry, AppSummary, RegistryError, UpdateFrequency, UpdatePreferences, default_apps_dir,
    ensure_bundle_missing, existing_bundle_icon, generated_app_executable, load_registry,
    load_settings, locate_shell_binary, plan_recreate_output_dir, registry_path, save_registry,
    save_settings, settings_path,
};
use crate::updates::{
    UpdateStatus, check_for_updates_default, current_epoch_secs, is_check_due,
    open_release_url as open_release_url_impl,
};

/// Convert Harbourlight's `Theme` enum into Tauri's optional window theme.
pub(crate) fn to_tauri_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

fn resolve_settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let data_dir = app.path().data_dir().map_err(|e| e.to_string())?;
    Ok(settings_path(&data_dir))
}

#[tauri::command]
pub fn get_theme(app: AppHandle) -> Result<Theme, String> {
    let path = resolve_settings_path(&app)?;
    let settings = load_settings(&path).map_err(|e| e.to_string())?;
    Ok(settings.theme)
}

#[tauri::command]
pub fn set_theme(app: AppHandle, theme: String) -> Result<Theme, String> {
    let parsed: Theme = theme.parse()
                             .map_err(|e: harbourlight_config::ConfigError| e.to_string())?;
    let path = resolve_settings_path(&app)?;
    let mut settings = load_settings(&path).unwrap_or_default();
    settings.theme = parsed;
    save_settings(&path, &settings).map_err(|e| e.to_string())?;
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_theme(to_tauri_theme(parsed));
    }
    Ok(parsed)
}

#[tauri::command]
pub fn get_update_preferences(app: AppHandle) -> Result<UpdatePreferences, String> {
    let path = resolve_settings_path(&app)?;
    let settings = load_settings(&path).map_err(|e| e.to_string())?;
    Ok(settings.update_preferences())
}

#[tauri::command]
pub fn set_update_preferences(app: AppHandle, auto_check_updates: bool,
                              update_check_frequency: String)
                              -> Result<UpdatePreferences, String> {
    let frequency: UpdateFrequency =
        update_check_frequency.parse()
                              .map_err(|e: RegistryError| e.to_string())?;
    let path = resolve_settings_path(&app)?;
    let mut settings = load_settings(&path).unwrap_or_default();
    settings.auto_check_updates = auto_check_updates;
    settings.update_check_frequency = frequency;
    save_settings(&path, &settings).map_err(|e| e.to_string())?;
    Ok(settings.update_preferences())
}

#[tauri::command]
pub async fn check_for_updates(app: AppHandle, force: bool)
                               -> Result<Option<UpdateStatus>, String> {
    let settings_file = resolve_settings_path(&app)?;
    let now = current_epoch_secs();
    if !force {
        let settings = load_settings(&settings_file).unwrap_or_default();
        if !is_check_due(settings.last_update_check,
                         now,
                         settings.auto_check_updates,
                         settings.update_check_frequency)
        {
            return Ok(None);
        }
    }

    let status = tauri::async_runtime::spawn_blocking(check_for_updates_default)
        .await
        .map_err(|e| format!("Update check task failed: {e}"))?
        .map_err(|e| e.to_string())?;

    let mut settings = load_settings(&settings_file).unwrap_or_default();
    settings.last_update_check = Some(status.checked_at);
    let _ = save_settings(&settings_file, &settings);

    Ok(Some(status))
}

#[tauri::command]
pub fn open_release_url(url: String) -> Result<(), String> {
    open_release_url_impl(&url).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_issue_report_context() -> Result<IssueReportContext, String> {
    let gh_ready = tauri::async_runtime::spawn_blocking(is_gh_ready)
        .await
        .map_err(|e| format!("GitHub CLI check failed: {e}"))?;
    Ok(IssueReportContext { repo: ISSUE_REPO_SLUG.to_owned(),
                            diagnostics: current_diagnostics(),
                            gh_ready })
}

#[tauri::command]
pub async fn submit_issue_report(title: String, description: String, kind: String)
                                 -> Result<IssueReportResult, String> {
    let parsed_kind = match kind.trim().to_ascii_lowercase().as_str() {
        "bug" => IssueKind::Bug,
        "enhancement" | "feature" => IssueKind::Enhancement,
        "other" => IssueKind::Other,
        other => return Err(format!("Unknown issue type: {other}")),
    };
    tauri::async_runtime::spawn_blocking(move || {
        submit_issue_report_impl(title, description, parsed_kind)
    }).await
      .map_err(|e| format!("Issue submission task failed: {e}"))?
}

#[tauri::command]
pub fn open_issue_url(url: String) -> Result<(), String> {
    if open_issue_url_impl(&url) {
        Ok(())
    }
    else {
        Err(format!("Issue link is not permitted or could not be opened: {url}"))
    }
}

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

fn current_shell_hash() -> Option<String> {
    file_sha256(&resolve_shell_binary().ok()?).ok()
}

#[tauri::command]
pub fn default_output_dir(app: AppHandle) -> Result<String, String> {
    Ok(resolve_default_apps_dir(&app)?.to_string_lossy()
                                      .into_owned())
}

#[tauri::command]
pub fn list_presets() -> Vec<AppPreset> {
    presets::list_presets()
}

#[tauri::command]
pub fn list_apps(app: AppHandle) -> Result<Vec<AppSummary>, String> {
    let path = resolve_registry_path(&app)?;
    let entries = load_registry(&path).map_err(|e| e.to_string())?;
    let shell_hash = current_shell_hash();
    Ok(entries.into_iter()
              .map(|entry| entry.into_summary_with(shell_hash.as_deref()))
              .collect())
}

async fn resolve_icon(parsed_url: &Url, icon_path: Option<String>, use_favicon: bool,
                      preserve_from: Option<&std::path::Path>)
                      -> Result<(Option<FaviconFile>, Option<PathBuf>), String> {
    if use_favicon {
        let fetch_url = parsed_url.clone();
        let file = tauri::async_runtime::spawn_blocking(move || fetch_site_favicon(&fetch_url))
            .await
            .map_err(|e| format!("Favicon fetch task failed: {e}"))?
            .map_err(|e| format!("Could not fetch site favicon: {e}"))?;
        let path = file.path().to_path_buf();
        return Ok((Some(file), Some(path)));
    }
    let explicit = icon_path.map(|p| p.trim().to_owned())
                            .filter(|p| !p.is_empty())
                            .map(PathBuf::from);
    if let Some(path) = explicit {
        return Ok((None, Some(path)));
    }
    if let Some(existing_path) = preserve_from.and_then(existing_bundle_icon) {
        let temp = FaviconFile::copy_from(&existing_path)
            .map_err(|e| format!("Failed to preserve existing icon: {e}"))?;
        let path = temp.path().to_path_buf();
        return Ok((Some(temp), Some(path)));
    }
    let temp = default_app_icon().map_err(|e| format!("Failed to load default icon: {e}"))?;
    let path = temp.path().to_path_buf();
    Ok((Some(temp), Some(path)))
}

#[tauri::command]
pub async fn create_app(app: AppHandle, name: String, url: String, icon_path: Option<String>,
                        theme: Option<String>, use_favicon: Option<bool>)
                        -> Result<AppSummary, String> {
    let parsed_url = Url::parse(url.trim()).map_err(|e| format!("Invalid URL: {e}"))?;
    let parsed_theme = match theme {
        Some(raw) if !raw.trim().is_empty() => raw.parse::<Theme>().map_err(|e| e.to_string())?,
        _ => Theme::System,
    };
    let shell_bin = resolve_shell_binary()?;
    let output_dir = resolve_default_apps_dir(&app)?;
    let profile_id = Uuid::new_v4();
    let bundle_id = derive_bundle_id(&name);
    let (_temp_icon, icon) =
        resolve_icon(&parsed_url, icon_path, use_favicon.unwrap_or(false), None).await?;

    let lock = app.state::<RegistryLock>();
    let _guard = lock.0.lock().await;
    let opts = GenOptions { name: name.trim().to_owned(),
                            url: parsed_url.clone(),
                            shell_bin,
                            output_dir,
                            icon,
                            blocklists: None,
                            bundle_id: Some(bundle_id.clone()),
                            profile_id: Some(profile_id),
                            theme: parsed_theme,
                            sign: cfg!(target_os = "macos"),
                            overwrite: false };
    let app_path = generate_app(&opts, TargetPlatform::host()).map_err(|e| e.to_string())?;

    let entry = AppEntry { profile_id,
                           name: opts.name,
                           url: parsed_url,
                           bundle_id,
                           app_path,
                           theme: parsed_theme,
                           shell_sha256: current_shell_hash() };
    let reg_path = resolve_registry_path(&app)?;
    let mut entries = load_registry(&reg_path).map_err(|e| e.to_string())?;
    entries.push(entry.clone());
    entries.sort_by_key(|item| item.name.to_ascii_lowercase());
    save_registry(&reg_path, &entries).map_err(|e| e.to_string())?;

    Ok(entry.into_summary())
}

#[tauri::command]
pub async fn update_app(app: AppHandle, profile_id: String, name: String, url: String,
                        icon_path: Option<String>, theme: Option<String>,
                        use_favicon: Option<bool>)
                        -> Result<AppSummary, String> {
    let id = Uuid::parse_str(&profile_id).map_err(|e| format!("Invalid profile ID: {e}"))?;
    let trimmed_name = name.trim().to_owned();
    let parsed_url = Url::parse(url.trim()).map_err(|e| format!("Invalid URL: {e}"))?;
    let parsed_theme = match theme {
        Some(raw) if !raw.trim().is_empty() => raw.parse::<Theme>().map_err(|e| e.to_string())?,
        _ => Theme::System,
    };

    let reg_path = resolve_registry_path(&app)?;
    let preview = load_registry(&reg_path).map_err(|e| e.to_string())?
                                          .into_iter()
                                          .find(|item| item.profile_id == id)
                                          .ok_or_else(|| RegistryError::NotFound(id).to_string())?;

    // The favicon fetch is a network call, so it runs before the registry lock
    // is taken.
    let (_temp_icon, icon) = resolve_icon(&parsed_url,
                                          icon_path,
                                          use_favicon.unwrap_or(false),
                                          Some(&preview.app_path)).await?;

    let lock = app.state::<RegistryLock>();
    let _guard = lock.0.lock().await;
    let mut entries = load_registry(&reg_path).map_err(|e| e.to_string())?;
    let idx = entries.iter()
                     .position(|item| item.profile_id == id)
                     .ok_or_else(|| RegistryError::NotFound(id).to_string())?;
    let existing = entries[idx].clone();

    let shell_bin = resolve_shell_binary()?;
    let output_dir = existing.app_path
                             .parent()
                             .map(PathBuf::from)
                             .map(Ok)
                             .unwrap_or_else(|| resolve_default_apps_dir(&app))?;
    let target_path = planned_app_path(&output_dir, &trimmed_name);
    let overwrite = target_path == existing.app_path;

    let opts = GenOptions { name: trimmed_name,
                            url: parsed_url.clone(),
                            shell_bin,
                            output_dir,
                            icon,
                            // Blocklists are not carried into rebuilt bundles; the shell
                            // refreshes shared lists at runtime.
                            blocklists: None,
                            bundle_id: Some(existing.bundle_id.clone()),
                            profile_id: Some(existing.profile_id),
                            theme: parsed_theme,
                            sign: cfg!(target_os = "macos"),
                            overwrite };
    let new_app_path = generate_app(&opts, TargetPlatform::host()).map_err(|e| e.to_string())?;

    if new_app_path != existing.app_path && existing.app_path.exists() {
        fs::remove_dir_all(&existing.app_path)
            .map_err(|e| format!("Failed to remove previous app bundle: {e}"))?;
    }

    let updated = AppEntry { profile_id:   existing.profile_id,
                             name:         opts.name,
                             url:          parsed_url,
                             bundle_id:    existing.bundle_id,
                             app_path:     new_app_path,
                             theme:        parsed_theme,
                             shell_sha256: current_shell_hash(), };
    entries[idx] = updated.clone();
    entries.sort_by_key(|item| item.name.to_ascii_lowercase());
    save_registry(&reg_path, &entries).map_err(|e| e.to_string())?;

    Ok(updated.into_summary())
}

#[tauri::command]
pub async fn recreate_app(app: AppHandle, profile_id: String) -> Result<AppSummary, String> {
    let id = Uuid::parse_str(&profile_id).map_err(|e| format!("Invalid profile ID: {e}"))?;
    let lock = app.state::<RegistryLock>();
    let _guard = lock.0.lock().await;
    let reg_path = resolve_registry_path(&app)?;
    let mut entries = load_registry(&reg_path).map_err(|e| e.to_string())?;
    let idx = entries.iter()
                     .position(|item| item.profile_id == id)
                     .ok_or_else(|| RegistryError::NotFound(id).to_string())?;
    let existing = entries[idx].clone();
    ensure_bundle_missing(&existing.app_path).map_err(|e| e.to_string())?;

    let shell_bin = resolve_shell_binary()?;
    let fallback_dir = resolve_default_apps_dir(&app)?;
    let output_dir = plan_recreate_output_dir(&existing.app_path, &fallback_dir);
    let temp_icon = default_app_icon().map_err(|e| format!("Failed to load default icon: {e}"))?;
    let icon = Some(temp_icon.path().to_path_buf());

    let opts = GenOptions { name: existing.name.clone(),
                            url: existing.url.clone(),
                            shell_bin,
                            output_dir,
                            icon,
                            blocklists: None,
                            bundle_id: Some(existing.bundle_id.clone()),
                            profile_id: Some(existing.profile_id),
                            theme: existing.theme,
                            sign: cfg!(target_os = "macos"),
                            overwrite: false };
    let app_path = generate_app(&opts, TargetPlatform::host()).map_err(|e| e.to_string())?;

    let updated = AppEntry { app_path,
                             shell_sha256: current_shell_hash(),
                             ..existing };
    entries[idx] = updated.clone();
    save_registry(&reg_path, &entries).map_err(|e| e.to_string())?;

    Ok(updated.into_summary())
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
pub async fn delete_app(app: AppHandle, profile_id: String) -> Result<(), String> {
    let id = Uuid::parse_str(&profile_id).map_err(|e| format!("Invalid profile ID: {e}"))?;
    let lock = app.state::<RegistryLock>();
    let _guard = lock.0.lock().await;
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

#[tauri::command]
pub async fn rebuild_outdated_apps(app: AppHandle, profile_ids: Vec<String>)
                                   -> Result<Vec<RebuildOutcome>, String> {
    let mut ids = Vec::with_capacity(profile_ids.len());
    for raw in &profile_ids {
        let id = Uuid::parse_str(raw).map_err(|e| format!("Invalid profile ID: {e}"))?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let reg_path = resolve_registry_path(&app)?;
    let shell_bin = resolve_shell_binary()?;
    let apps_root = resolve_default_apps_dir(&app)?;
    let shell_hash =
        file_sha256(&shell_bin).map_err(|e| format!("Cannot read bundled shell: {e}"))?;
    // Held through load, every rebuild, and save; entries are read under the
    // lock, so a concurrent delete cannot leave an entry that is rebuilt
    // after its removal.
    let lock = app.state::<RegistryLock>();
    let _guard = lock.0.lock().await;
    tauri::async_runtime::spawn_blocking(move || {
        let entries = load_registry(&reg_path).map_err(|e| e.to_string())?;
        let mut rebuilt_hashes = Vec::new();
        let mut outcomes = Vec::with_capacity(ids.len());
        for id in ids {
            let Some(slot) = entries.iter().find(|item| item.profile_id == id)
            else {
                outcomes.push(RebuildOutcome { profile_id: id,
                                               name:       String::new(),
                                               error:      Some(RegistryError::NotFound(id).to_string()), });
                continue;
            };
            let ctx = RebuildContext { shell_bin:    &shell_bin,
                                       shell_sha256: &shell_hash,
                                       sign:         cfg!(target_os = "macos"),
                                       apps_root:    &apps_root,
                                       registry:     &entries, };
            let error = match rebuild_entry(slot, &ctx) {
                Ok(rebuilt) => {
                    rebuilt_hashes.push((id, rebuilt.shell_sha256));
                    None
                }
                Err(err) => Some(err),
            };
            outcomes.push(RebuildOutcome { profile_id: id,
                                           name: slot.name.clone(),
                                           error });
        }
        // Re-read so registry edits made during the rebuild are not overwritten.
        let mut latest = load_registry(&reg_path).map_err(|e| e.to_string())?;
        for (id, hash) in rebuilt_hashes {
            if let Some(entry) = latest.iter_mut().find(|item| item.profile_id == id) {
                entry.shell_sha256 = hash;
            }
        }
        save_registry(&reg_path, &latest).map_err(|e| e.to_string())?;
        Ok(outcomes)
    }).await
      .map_err(|e| format!("Rebuild task failed: {e}"))?
}
