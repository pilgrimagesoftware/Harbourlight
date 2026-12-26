use std::fs;
use std::path::{Path, PathBuf};

use harbourlight_app::registry::{
    AppEntry, AppSettings, RegistryError, default_apps_dir, ensure_bundle_missing,
    existing_bundle_icon, generated_app_executable, is_outdated, load_registry, load_settings,
    locate_shell_binary, plan_recreate_output_dir, planned_app_path, registry_path, save_registry,
    save_settings, settings_path,
};
use harbourlight_config::Theme;
use url::Url;
use uuid::Uuid;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hl-app-{tag}-{}", Uuid::new_v4()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn registry_roundtrips_atomically_and_reports_existence() {
    let dir = scratch("roundtrip");
    let reg = registry_path(&dir);
    assert!(load_registry(&reg).unwrap().is_empty());

    let existing_app = dir.join("Mail.app");
    fs::create_dir_all(&existing_app).unwrap();

    let entries = vec![AppEntry { profile_id:   Uuid::new_v4(),
                                  name:         "zeta".to_owned(),
                                  url:          Url::parse("https://zeta.example.com/").unwrap(),
                                  bundle_id:    "app.harbourlight.generated.zeta".to_owned(),
                                  app_path:     dir.join("Missing.app"),
                                  theme:        Theme::Dark,
                                  shell_sha256: None, },
                       AppEntry { profile_id:   Uuid::new_v4(),
                                  name:         "Alpha".to_owned(),
                                  url:          Url::parse("https://alpha.example.com/").unwrap(),
                                  bundle_id:    "app.harbourlight.generated.alpha".to_owned(),
                                  app_path:     existing_app,
                                  theme:        Theme::System,
                                  shell_sha256: None, }];

    save_registry(&reg, &entries).unwrap();
    let loaded = load_registry(&reg).unwrap();
    assert_eq!(loaded.len(), 2);
    // Sorted case-insensitively by name.
    assert_eq!(loaded[0].name, "Alpha");
    assert!(loaded[0].clone().into_summary().exists);
    assert_eq!(loaded[1].name, "zeta");
    assert!(!loaded[1].clone().into_summary().exists);

    // No leftover temp files beside apps.json.
    let files: Vec<_> = fs::read_dir(reg.parent().unwrap()).unwrap()
                                                           .map(|e| e.unwrap().file_name())
                                                           .collect();
    assert_eq!(files.len(), 1);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn locates_shell_beside_exe_or_in_resources_and_errors_when_missing() {
    let bin_name = if cfg!(target_os = "windows") {
        "harbourlight-shell.exe"
    }
    else {
        "harbourlight-shell"
    };

    let empty = scratch("shell-missing");
    assert!(matches!(locate_shell_binary(&empty),
                     Err(RegistryError::ShellNotFound)));

    let beside = scratch("shell-beside");
    let beside_bin = beside.join(bin_name);
    fs::write(&beside_bin, b"stub").unwrap();
    assert_eq!(locate_shell_binary(&beside).unwrap(), beside_bin);

    let bundle_exe = scratch("shell-bundle").join("MacOS");
    let res_bin = bundle_exe.join("../Resources").join(bin_name);
    fs::create_dir_all(res_bin.parent().unwrap()).unwrap();
    fs::write(&res_bin, b"stub").unwrap();
    assert_eq!(locate_shell_binary(&bundle_exe).unwrap(), res_bin);

    let _ = fs::remove_dir_all(&empty);
    let _ = fs::remove_dir_all(&beside);
    let _ = fs::remove_dir_all(bundle_exe.parent().unwrap());
}

#[test]
fn default_apps_dir_and_executable_paths_match_platform() {
    let data = Path::new("/data");
    let home = Path::new("/home/user");
    let out = default_apps_dir(data, Some(home));
    if cfg!(target_os = "macos") {
        assert_eq!(out, Path::new("/home/user/Applications"));
        assert_eq!(generated_app_executable(Path::new("/Apps/Mail.app")),
                   Path::new("/Apps/Mail.app/Contents/MacOS/harbourlight-shell"));
    }
    else if cfg!(target_os = "windows") {
        assert_eq!(out, Path::new("/data/Harbourlight/Apps"));
        assert_eq!(generated_app_executable(Path::new("/Apps/Mail")),
                   Path::new("/Apps/Mail/harbourlight-shell.exe"));
    }
    else {
        assert_eq!(out, Path::new("/data/Harbourlight/Apps"));
        assert_eq!(generated_app_executable(Path::new("/Apps/Mail")),
                   Path::new("/Apps/Mail/harbourlight-shell"));
    }
}

#[test]
fn settings_roundtrip_atomically_with_system_default() {
    let dir = scratch("settings");
    let path = settings_path(&dir);
    assert_eq!(load_settings(&path).unwrap(), AppSettings::default());

    let dark = AppSettings { theme:                  Theme::Dark,
                             auto_check_updates:     false,
                             update_check_frequency:
                                 harbourlight_app::registry::UpdateFrequency::Weekly,
                             last_update_check:      Some(1_766_500_000), };
    save_settings(&path, &dark).unwrap();
    assert_eq!(load_settings(&path).unwrap(), dark);

    // Backward compatibility: older settings.json containing only `theme`
    // defaults auto_check_updates=true and update_check_frequency=daily.
    fs::write(&path, r#"{"theme":"light"}"#).unwrap();
    let legacy = load_settings(&path).unwrap();
    assert_eq!(legacy.theme, Theme::Light);
    assert!(legacy.auto_check_updates);
    assert_eq!(legacy.update_check_frequency,
               harbourlight_app::registry::UpdateFrequency::Daily);
    assert_eq!(legacy.last_update_check, None);

    let files: Vec<_> = fs::read_dir(path.parent().unwrap()).unwrap()
                                                            .map(|e| e.unwrap().file_name())
                                                            .collect();
    assert_eq!(files.len(), 1);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn locates_existing_bundle_icon_per_platform() {
    let dir = scratch("existing-icon");
    assert_eq!(existing_bundle_icon(&dir), None);

    let expected = if cfg!(target_os = "macos") {
        dir.join("Contents/Resources/AppIcon.icns")
    }
    else if cfg!(target_os = "windows") {
        dir.join("icon.ico")
    }
    else {
        dir.join("icon.png")
    };
    fs::create_dir_all(expected.parent().unwrap()).unwrap();
    fs::write(&expected, b"icon").unwrap();
    assert_eq!(existing_bundle_icon(&dir), Some(expected));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn recreate_helpers_refuse_existing_bundles_and_choose_output_dir() {
    let dir = scratch("recreate");
    let missing = dir.join("Mail.app");
    assert!(ensure_bundle_missing(&missing).is_ok());

    let fallback = Path::new("/fallback/apps");
    assert_eq!(plan_recreate_output_dir(&missing, fallback), dir);
    assert_eq!(plan_recreate_output_dir(Path::new("Mail.app"), fallback),
               fallback);
    assert_eq!(plan_recreate_output_dir(Path::new("/"), fallback), fallback);

    fs::create_dir_all(&missing).unwrap();
    let err = ensure_bundle_missing(&missing).unwrap_err();
    assert!(matches!(err, RegistryError::AlreadyExists(ref p) if p == &missing));
    assert!(err.to_string().contains("already exists"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn outdated_detection_matches_changed_missing_and_unknown_hashes() {
    assert!(!is_outdated(true, Some("a"), Some("a")));
    assert!(is_outdated(true, Some("a"), Some("b")));
    assert!(is_outdated(true, None, Some("b")));
    assert!(!is_outdated(false, Some("a"), Some("b")));
    assert!(!is_outdated(true, Some("a"), None));
}

#[test]
fn planned_app_path_sanitizes_name_under_output_dir() {
    let dir = Path::new("/apps");
    let planned = planned_app_path(dir, "My/App");
    assert_eq!(planned.parent(), Some(dir));
    assert!(!planned.file_name().unwrap().to_string_lossy().contains('/'));
    assert_eq!(planned.extension().is_some_and(|e| e == "app"),
               cfg!(target_os = "macos"));
}

#[test]
fn into_summary_never_reports_outdated() {
    let entry = AppEntry { profile_id:   Uuid::new_v4(),
                           name:         "X".to_owned(),
                           url:          Url::parse("https://x.example/").unwrap(),
                           bundle_id:    "b".to_owned(),
                           app_path:     std::env::temp_dir(),
                           theme:        Theme::System,
                           shell_sha256: None, };
    assert!(!entry.into_summary().outdated);
}
