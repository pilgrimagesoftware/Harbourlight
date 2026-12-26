use std::fs;
use std::path::PathBuf;

use harbourlight_app::outdated::{file_sha256, is_outdated, rebuild_entry};
use harbourlight_app::registry::{AppEntry, existing_bundle_icon};
use harbourlight_config::Theme;
use url::Url;
use uuid::Uuid;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hl-outdated-{tag}-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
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
fn file_sha256_is_stable_and_content_sensitive() {
    let dir = scratch("hash");
    let file = dir.join("shell");
    fs::write(&file, b"abc").unwrap();
    assert_eq!(file_sha256(&file).unwrap(),
               "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    fs::write(&file, b"abd").unwrap();
    assert_ne!(file_sha256(&file).unwrap(),
               "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

#[test]
fn rebuild_preserves_metadata_and_icon_and_records_hash() {
    let dir = scratch("rebuild");
    let shell = dir.join("harbourlight-shell");
    fs::write(&shell, b"new-shell").unwrap();
    let apps = dir.join("apps");
    fs::create_dir_all(&apps).unwrap();
    let app_path = if cfg!(target_os = "macos") {
        apps.join("Mail.app")
    }
    else {
        apps.join("Mail")
    };
    let entry = AppEntry { profile_id:   Uuid::new_v4(),
                           name:         "Mail".to_owned(),
                           url:          Url::parse("https://mail.example.com/").unwrap(),
                           bundle_id:    "app.harbourlight.generated.mail".to_owned(),
                           app_path:     app_path.clone(),
                           theme:        Theme::Dark,
                           shell_sha256: Some("old".to_owned()), };

    // Build the initial bundle with an old shell and a distinctive icon.
    let old_shell = dir.join("old-shell");
    fs::write(&old_shell, b"old-shell").unwrap();
    let icon = dir.join(if cfg!(target_os = "macos") {
                            "i.icns"
                        }
                        else if cfg!(target_os = "windows") {
                            "i.ico"
                        }
                        else {
                            "i.png"
                        });
    fs::write(&icon, b"icon-bytes").unwrap();
    let opts = harbourlight_gen::GenOptions { name:       entry.name.clone(),
                                              url:        entry.url.clone(),
                                              shell_bin:  old_shell,
                                              output_dir: apps,
                                              icon:       Some(icon),
                                              blocklists: None,
                                              bundle_id:  Some(entry.bundle_id.clone()),
                                              profile_id: Some(entry.profile_id),
                                              theme:      entry.theme,
                                              sign:       false,
                                              overwrite:  false, };
    harbourlight_gen::generate_app(&opts, harbourlight_gen::TargetPlatform::host()).unwrap();
    let icon_before = fs::read(existing_bundle_icon(&app_path).unwrap()).unwrap();

    let rebuilt = rebuild_entry(&entry, &shell, "newhash", false).unwrap();

    assert_eq!(rebuilt.shell_sha256.as_deref(), Some("newhash"));
    assert_eq!((rebuilt.profile_id, &rebuilt.bundle_id, &rebuilt.url, rebuilt.theme),
               (entry.profile_id, &entry.bundle_id, &entry.url, entry.theme));
    assert_eq!(rebuilt.app_path, app_path);
    assert_eq!(fs::read(existing_bundle_icon(&app_path).unwrap()).unwrap(),
               icon_before);
    let exe = harbourlight_app::registry::generated_app_executable(&app_path);
    assert_eq!(fs::read(exe).unwrap(), b"new-shell");
}

#[test]
fn rebuild_reports_missing_bundle() {
    let dir = scratch("missing");
    let shell = dir.join("harbourlight-shell");
    fs::write(&shell, b"x").unwrap();
    let entry = AppEntry { profile_id:   Uuid::new_v4(),
                           name:         "Gone".to_owned(),
                           url:          Url::parse("https://gone.example.com/").unwrap(),
                           bundle_id:    "app.harbourlight.generated.gone".to_owned(),
                           app_path:     dir.join("Gone.app"),
                           theme:        Theme::System,
                           shell_sha256: None, };
    assert!(rebuild_entry(&entry, &shell, "h", false).unwrap_err()
                                                     .contains("no longer exists"));
}

#[test]
fn rebuild_refuses_bundle_whose_path_does_not_match_its_name() {
    let dir = scratch("mismatch");
    let shell = dir.join("harbourlight-shell");
    fs::write(&shell, b"x").unwrap();
    let other = dir.join("Other.app");
    fs::create_dir_all(&other).unwrap();
    let entry = AppEntry { profile_id:   Uuid::new_v4(),
                           name:         "Mail".to_owned(),
                           url:          Url::parse("https://mail.example.com/").unwrap(),
                           bundle_id:    "app.harbourlight.generated.mail".to_owned(),
                           app_path:     other.clone(),
                           theme:        Theme::System,
                           shell_sha256: None, };
    assert!(rebuild_entry(&entry, &shell, "h", false).unwrap_err()
                                                     .contains("does not match"));
    assert!(other.exists());
}
