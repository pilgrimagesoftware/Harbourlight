use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use harbourlight_blocker::{DEFAULT_RULES, FilterSubscription};
use harbourlight_shell::updater::{
    UpdateError, needs_refresh, read_bounded, refresh_subscriptions_if_stale, write_atomic,
};
use harbourlight_shell::{
    BlocklistSource, ShellError, data_directory, load_blocklist, load_blocklists,
    load_blocklists_with_source, load_config, shared_blocklists_dir,
};
use uuid::Uuid;

const ID: &str = "6f0c1d2e-3a4b-4c5d-8e9f-0a1b2c3d4e5f";
const DOC: &str = r#"{"name":"Mail","url":"https://mail.example.com/","profile_id":"6f0c1d2e-3a4b-4c5d-8e9f-0a1b2c3d4e5f"}"#;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hl-shell-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn finds_config_beside_executable_or_in_bundle_resources() {
    let cases = [("beside", "harbourlight.json"),
                 ("bundle", "../Resources/harbourlight.json")];
    for (tag, rel) in cases {
        let exe_dir = scratch(tag).join("MacOS");
        let target = exe_dir.join(rel);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(&target, DOC).unwrap();
        assert_eq!(load_config(&exe_dir).unwrap().name, "Mail", "{tag}");
    }
}

#[test]
fn missing_config_is_reported() {
    let exe_dir = scratch("missing");
    assert!(matches!(load_config(&exe_dir), Err(ShellError::ConfigNotFound)));
}

#[test]
fn data_directory_is_keyed_by_profile_id() {
    let id = Uuid::parse_str(ID).unwrap();
    let path = data_directory(Path::new("/data"), &id);
    assert_eq!(path, Path::new(&format!("/data/Harbourlight/{ID}")));
}

#[test]
fn load_blocklist_prefers_custom_file_and_falls_back_to_defaults() {
    let empty_dir = scratch("blocklist-default");
    assert_eq!(load_blocklist(&empty_dir).len(), DEFAULT_RULES.len());

    let custom_dir = scratch("blocklist-custom").join("MacOS");
    let target = custom_dir.join("../Resources/blocklist.txt");
    fs::create_dir_all(target.parent().unwrap()).unwrap();
    fs::write(&target, "! comment\n||ads.test^\n").unwrap();
    assert_eq!(load_blocklist(&custom_dir), vec!["||ads.test^"]);
}

#[test]
fn load_blocklists_loads_sorted_directory_lists_per_file() {
    let exe_dir = scratch("blocklists-dir").join("MacOS");
    let dir = exe_dir.join("../Resources/blocklists");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("02-privacy.txt"), "||tracker.test^\n").unwrap();
    fs::write(dir.join("01-ads.txt"), "! header\n||ads.test^\n").unwrap();
    fs::write(dir.join("README.md"), "ignored").unwrap();

    let lists = load_blocklists(&exe_dir);
    assert_eq!(lists.len(), 2);
    assert_eq!(lists[0].name, "01-ads");
    assert_eq!(lists[0].rules, vec!["||ads.test^"]);
    assert_eq!(lists[1].name, "02-privacy");
    assert_eq!(lists[1].rules, vec!["||tracker.test^"]);
}

#[test]
fn load_blocklists_with_source_enforces_precedence() {
    let shared = shared_blocklists_dir(&scratch("shared-root"));
    fs::create_dir_all(&shared).unwrap();
    fs::write(shared.join("01-shared.txt"), "||shared.test^\n").unwrap();

    // No local override -> loads shared.
    let empty_exe = scratch("shared-no-local").join("MacOS");
    let (lists, source) = load_blocklists_with_source(&empty_exe, Some(&shared));
    assert_eq!(source, BlocklistSource::Shared);
    assert_eq!(lists.len(), 1);
    assert_eq!(lists[0].name, "01-shared");
    assert_eq!(lists[0].rules, vec!["||shared.test^"]);

    // Local blocklist.txt overrides shared.
    let file_exe = scratch("shared-local-file").join("MacOS");
    let local_file = file_exe.join("../Resources/blocklist.txt");
    fs::create_dir_all(local_file.parent().unwrap()).unwrap();
    fs::write(&local_file, "||local-file.test^\n").unwrap();
    let (lists, source) = load_blocklists_with_source(&file_exe, Some(&shared));
    assert_eq!(source, BlocklistSource::LocalOverride);
    assert_eq!(lists[0].rules, vec!["||local-file.test^"]);

    // Local blocklists/ overrides both blocklist.txt and shared.
    let dir_exe = scratch("shared-local-dir").join("MacOS");
    let local_dir = dir_exe.join("../Resources/blocklists");
    fs::create_dir_all(&local_dir).unwrap();
    fs::write(local_dir.join("01-local.txt"), "||local-dir.test^\n").unwrap();
    let (lists, source) = load_blocklists_with_source(&dir_exe, Some(&shared));
    assert_eq!(source, BlocklistSource::LocalOverride);
    assert_eq!(lists[0].rules, vec!["||local-dir.test^"]);

    // Empty/missing shared and no local -> Default.
    let missing_shared = scratch("shared-missing").join("blocklists");
    let (lists, source) = load_blocklists_with_source(&empty_exe, Some(&missing_shared));
    assert_eq!(source, BlocklistSource::Default);
    assert_eq!(lists[0].rules.len(), DEFAULT_RULES.len());
}

#[test]
fn updater_helpers_validate_bounds_staleness_and_atomic_write() {
    assert_eq!(read_bounded(b"hello".as_slice(), 5).unwrap(), b"hello");
    assert!(matches!(read_bounded(b"hello!".as_slice(), 5),
                     Err(UpdateError::TooLarge)));

    let dir = scratch("updater-atomic");
    let path = write_atomic(&dir, "01-test.txt", "||ads.test^\n").unwrap();
    assert_eq!(fs::read_to_string(&path).unwrap(), "||ads.test^\n");
    // No leftover temp files.
    let entries: Vec<_> = fs::read_dir(&dir).unwrap()
                                            .map(|e| e.unwrap().file_name())
                                            .collect();
    assert_eq!(entries.len(), 1);

    // Fresh file does not need refresh; missing file does.
    assert!(!needs_refresh(&path, SystemTime::now(), Duration::from_secs(3600)));
    assert!(needs_refresh(&dir.join("missing.txt"),
                          SystemTime::now(),
                          Duration::from_secs(3600)));

    // When all subscriptions are fresh, returns 0 without making requests.
    let subs = [FilterSubscription { name:      "test",
                                     file_name: "01-test.txt",
                                     url:       "https://invalid.example.invalid/list.txt", }];
    assert_eq!(refresh_subscriptions_if_stale(&dir, &subs, Duration::from_secs(3600)),
               0);
}

#[test]
#[ignore = "hits live easylist.to endpoints"]
fn live_refresh_downloads_default_subscriptions() {
    use harbourlight_blocker::{DEFAULT_REFRESH_INTERVAL, DEFAULT_SUBSCRIPTIONS};

    let dir = scratch("live-refresh");
    let updated =
        refresh_subscriptions_if_stale(&dir, DEFAULT_SUBSCRIPTIONS, DEFAULT_REFRESH_INTERVAL);
    assert_eq!(updated, DEFAULT_SUBSCRIPTIONS.len());
    for sub in DEFAULT_SUBSCRIPTIONS {
        let content = fs::read_to_string(dir.join(sub.file_name)).unwrap();
        assert!(content.len() > 100_000, "{} unexpectedly small", sub.name);
    }
    let _ = fs::remove_dir_all(&dir);
}
