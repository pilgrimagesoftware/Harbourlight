use std::fs;
use std::path::PathBuf;

use harbourlight_app::outdated::{
    MAX_REBUILD_BATCH, RebuildContext, apply_rebuilt, file_sha256, parse_profile_ids,
    rebuild_batch, rebuild_entry, shell_hash_from, verify_shell_unchanged,
};
use harbourlight_app::registry::{AppEntry, existing_bundle_icon};
use harbourlight_config::Theme;
use url::Url;
use uuid::Uuid;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hl-outdated-{tag}-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn ctx<'a>(shell: &'a std::path::Path, root: &'a std::path::Path, registry: &'a [AppEntry])
           -> RebuildContext<'a> {
    RebuildContext { shell_bin: shell,
                     shell_sha256: "newhash",
                     sign: false,
                     apps_root: root,
                     registry }
}

fn entry_at(app_path: PathBuf, name: &str) -> AppEntry {
    AppEntry { profile_id: Uuid::new_v4(),
               name: name.to_owned(),
               url: Url::parse("https://mail.example.com/").unwrap(),
               bundle_id: "app.harbourlight.generated.mail".to_owned(),
               app_path,
               theme: Theme::System,
               shell_sha256: None }
}

fn marker(app_path: &std::path::Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        app_path.join("Contents/Resources/harbourlight.json")
    }
    else {
        app_path.join("harbourlight.json")
    }
}

/// Fake bundle directory named after `name` with a config marker for `entry`.
fn fake_bundle(apps: &std::path::Path, name: &str, profile_id: Uuid) -> AppEntry {
    let path = apps.join(if cfg!(target_os = "macos") {
                             format!("{name}.app")
                         }
                         else {
                             name.to_owned()
                         });
    let mut entry = entry_at(path.clone(), name);
    entry.profile_id = profile_id;
    fs::create_dir_all(marker(&path).parent().unwrap()).unwrap();
    fs::write(marker(&path),
              format!(r#"{{"name":"{name}","url":"https://mail.example.com/","profile_id":"{profile_id}"}}"#)).unwrap();
    entry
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

    let apps_root = app_path.parent().unwrap();
    let real_hash = file_sha256(&shell).unwrap();
    let registry = std::slice::from_ref(&entry);
    let context = RebuildContext { shell_sha256: &real_hash,
                                   ..ctx(&shell, apps_root, registry) };
    let rebuilt = rebuild_entry(&entry, &context).unwrap();

    assert_eq!(rebuilt.shell_sha256.as_deref(), Some(real_hash.as_str()));
    assert_eq!((rebuilt.profile_id, &rebuilt.bundle_id, &rebuilt.url, rebuilt.theme),
               (entry.profile_id, &entry.bundle_id, &entry.url, entry.theme));
    assert_eq!(rebuilt.app_path, app_path);
    assert_eq!(fs::read(existing_bundle_icon(&app_path).unwrap()).unwrap(),
               icon_before);
    let exe = harbourlight_app::registry::generated_app_executable(&app_path);
    assert_eq!(fs::read(exe).unwrap(), b"new-shell");

    // A source hash that no longer matches the copied binary is rejected.
    let stale = ctx(&shell, apps_root, registry);
    let err = rebuild_entry(&entry, &stale).unwrap_err();
    assert!(err.contains("changed while rebuilding"), "{err}");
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
    let reg = [entry.clone()];
    assert!(rebuild_entry(&entry, &ctx(&shell, &dir, &reg)).unwrap_err()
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
    let reg = [entry.clone()];
    assert!(rebuild_entry(&entry, &ctx(&shell, &dir, &reg)).unwrap_err()
                                                           .contains("does not match"));
    assert!(other.exists());
}

fn guard_setup(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
    let dir = scratch(tag);
    let shell = dir.join("shell");
    fs::write(&shell, b"x").unwrap();
    let apps = dir.join("apps");
    fs::create_dir_all(&apps).unwrap();
    (dir, shell, apps)
}

#[cfg(unix)]
#[test]
fn rebuild_refuses_symlinked_bundle() {
    let (dir, shell, apps) = guard_setup("symlink");
    let real = fake_bundle(&dir, "Real", Uuid::new_v4());
    let mut entry = entry_at(apps.join(if cfg!(target_os = "macos") {
                                           "Mail.app"
                                       }
                                       else {
                                           "Mail"
                                       }),
                             "Mail");
    std::os::unix::fs::symlink(&real.app_path, &entry.app_path).unwrap();
    entry.profile_id = real.profile_id;
    let reg = [entry.clone()];
    assert!(rebuild_entry(&entry, &ctx(&shell, &apps, &reg)).unwrap_err()
                                                            .contains("symbolic link"));
    assert!(real.app_path.exists());
}

#[test]
fn rebuild_refuses_bundle_outside_apps_root() {
    let (dir, shell, apps) = guard_setup("outside");
    let elsewhere = dir.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    let entry = fake_bundle(&elsewhere, "Mail", Uuid::new_v4());
    let reg = [entry.clone()];
    assert!(rebuild_entry(&entry, &ctx(&shell, &apps, &reg)).unwrap_err()
                                                            .contains("outside the apps folder"));
}

#[test]
fn rebuild_refuses_bundle_without_config_marker() {
    let (_dir, shell, apps) = guard_setup("nomarker");
    let entry = fake_bundle(&apps, "Mail", Uuid::new_v4());
    fs::remove_file(marker(&entry.app_path)).unwrap();
    let reg = [entry.clone()];
    assert!(rebuild_entry(&entry, &ctx(&shell, &apps, &reg)).unwrap_err()
                                                            .contains("not a Harbourlight app bundle"));
}

#[test]
fn rebuild_refuses_bundle_with_mismatched_profile_id() {
    let (_dir, shell, apps) = guard_setup("badmarker");
    let mut entry = fake_bundle(&apps, "Mail", Uuid::new_v4());
    entry.profile_id = Uuid::new_v4();
    let reg = [entry.clone()];
    assert!(rebuild_entry(&entry, &ctx(&shell, &apps, &reg)).unwrap_err()
                                                            .contains("not a Harbourlight app bundle"));
}

#[test]
fn rebuild_refuses_path_shared_with_another_entry() {
    let (_dir, shell, apps) = guard_setup("collide");
    let entry = fake_bundle(&apps, "Mail", Uuid::new_v4());
    let mut other = entry_at(entry.app_path.clone(), "Mail");
    other.profile_id = Uuid::new_v4();
    let reg = [entry.clone(), other];
    assert!(rebuild_entry(&entry, &ctx(&shell, &apps, &reg)).unwrap_err()
                                                            .contains("shares the bundle path"));
}

#[cfg(target_os = "macos")]
#[test]
fn rebuild_refuses_case_only_duplicate_path() {
    let (_dir, shell, apps) = guard_setup("casedup");
    let entry = fake_bundle(&apps, "Mail", Uuid::new_v4());
    let other = entry_at(apps.join("MAIL.app"), "MAIL");
    let reg = [entry.clone(), other];
    assert!(rebuild_entry(&entry, &ctx(&shell, &apps, &reg)).unwrap_err()
                                                            .contains("shares the bundle path"));
}

#[test]
fn hash_cache_reuses_result_until_mtime_or_len_changes() {
    use std::time::{Duration, SystemTime};

    use harbourlight_app::outdated::HashCache;

    let dir = scratch("hashcache");
    let file = dir.join("shell");
    fs::write(&file, b"one").unwrap();
    let cache = HashCache::new();

    let first = cache.sha256(&file).unwrap();
    assert_eq!(cache.sha256(&file).unwrap(), first);
    assert_eq!(cache.computations(), 1);

    // Same length, newer mtime.
    fs::write(&file, b"two").unwrap();
    let f = fs::File::options().write(true).open(&file).unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(10))
     .unwrap();
    let second = cache.sha256(&file).unwrap();
    assert_ne!(second, first);
    assert_eq!(cache.computations(), 2);

    // Different length.
    fs::write(&file, b"three").unwrap();
    assert_ne!(cache.sha256(&file).unwrap(), second);
    assert_eq!(cache.computations(), 3);
}

#[test]
fn parse_profile_ids_dedupes_in_order_and_rejects_bad_input() {
    let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
    let raw = [a, b, a].map(|id| id.to_string());
    assert_eq!(parse_profile_ids(&raw).unwrap(), vec![a, b]);
    assert!(parse_profile_ids(&["nope".to_owned()]).is_err());
}

#[test]
fn parse_profile_ids_caps_batch_size_before_deduping() {
    let raw = vec![Uuid::nil().to_string(); MAX_REBUILD_BATCH + 1];
    assert!(parse_profile_ids(&raw).unwrap_err().contains("Too many"));
    assert_eq!(parse_profile_ids(&raw[..MAX_REBUILD_BATCH]).unwrap().len(),
               1);
}

#[test]
fn rebuild_batch_reports_unknown_ids_without_a_name_and_continues() {
    let dir = scratch("batch");
    let shell = dir.join("shell");
    fs::write(&shell, b"x").unwrap();
    let apps = dir.join("apps");
    fs::create_dir_all(&apps).unwrap();
    let known = fake_bundle(&apps, "Mail", Uuid::new_v4());
    let unknown = Uuid::new_v4();
    let registry = [known.clone()];
    let batch = rebuild_batch(&[unknown, known.profile_id], &ctx(&shell, &apps, &registry));
    assert_eq!(batch.outcomes[0].name, None);
    assert!(batch.outcomes[0].error
                             .as_deref()
                             .unwrap()
                             .contains("not found"));
    assert_eq!(batch.outcomes[1].name.as_deref(), Some("Mail"));
    assert!(batch.outcomes[1].error.is_some()
            != batch.rebuilt.iter().any(|(id, _)| *id == known.profile_id));
}

#[test]
fn apply_rebuilt_updates_only_rebuilt_entries() {
    let mut entries = vec![entry_at(PathBuf::from("/a"), "A"),
                           entry_at(PathBuf::from("/b"), "B")];
    let id = entries[0].profile_id;
    apply_rebuilt(&mut entries,
                  vec![(id, Some("h".to_owned())), (Uuid::new_v4(), None)]);
    assert_eq!(entries[0].shell_sha256.as_deref(), Some("h"));
    assert_eq!(entries[1].shell_sha256, None);
}

#[test]
fn verify_shell_unchanged_rejects_a_source_edited_after_hashing() {
    let dir = scratch("unchanged");
    let shell = dir.join("harbourlight-shell");
    fs::write(&shell, b"before").unwrap();
    let hash = file_sha256(&shell).unwrap();
    assert!(verify_shell_unchanged(&shell, &hash).is_ok());
    fs::write(&shell, b"swapped").unwrap();
    let err = verify_shell_unchanged(&shell, &hash).unwrap_err();
    assert!(err.contains("changed while rebuilding"), "{err}");
}

#[test]
fn shell_hash_from_returns_none_for_unlocatable_or_unreadable_shell() {
    let dir = scratch("no-shell");
    assert_eq!(shell_hash_from(Err("missing".to_owned())), None);
    assert_eq!(shell_hash_from(Ok(dir.join("absent"))), None);
}
