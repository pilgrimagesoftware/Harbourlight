use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use harbourlight_blocker::{DEFAULT_RULES, FilterSubscription};
use harbourlight_shell::updater::{
    CacheValidators, UpdateError, format_validators, meta_file_name, needs_refresh,
    parse_validators, read_bounded, read_validators, refresh_subscriptions_if_stale, write_atomic,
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

#[test]
fn validator_sidecar_roundtrips_and_ignores_missing_list() {
    let validators = CacheValidators { etag:          Some("\"abc-123\"".to_owned()),
                                       last_modified:
                                           Some("Mon, 21 Dec 2026 00:00:00 GMT".to_owned()), };
    let encoded = format_validators(&validators);
    assert_eq!(parse_validators(&encoded), validators);
    assert_eq!(parse_validators("etag=   \nlast-modified=ok\n"),
               CacheValidators { etag:          None,
                                 last_modified: Some("ok".to_owned()), });
    assert_eq!(format_validators(&CacheValidators { etag:
                                                        Some("bad\r\nInjected: 1".to_owned()),
                                                    last_modified: Some("ok".to_owned()), }),
               "last-modified=ok\n");

    let dir = scratch("validators-missing");
    write_atomic(&dir, &meta_file_name("01-test.txt"), &encoded).unwrap();
    // List file does not exist yet -> validators ignored so server never sends
    // 304.
    assert_eq!(read_validators(&dir, "01-test.txt"),
               CacheValidators::default());
    write_atomic(&dir, "01-test.txt", "||ads.test^\n").unwrap();
    assert_eq!(read_validators(&dir, "01-test.txt"), validators);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn conditional_refresh_sends_validators_and_handles_304() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let handle = std::thread::spawn(move || {
        // First request: 200 OK with ETag + Last-Modified.
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0_u8; 2048];
        let n = stream.read(&mut buf).unwrap();
        let req1 = String::from_utf8_lossy(&buf[..n]).to_ascii_lowercase();
        assert!(!req1.contains("if-none-match:"));
        let body = "! Test list\n||ads.test^\n";
        let resp1 = format!("HTTP/1.1 200 OK\r\n\
                             Content-Type: text/plain\r\n\
                             ETag: \"v1\"\r\n\
                             Last-Modified: Mon, 21 Dec 2026 00:00:00 GMT\r\n\
                             Content-Length: {}\r\n\
                             Connection: close\r\n\r\n{body}",
                            body.len());
        stream.write_all(resp1.as_bytes()).unwrap();
        drop(stream);

        // Second request: must include both validators; reply 304 Not Modified.
        let (mut stream, _) = listener.accept().unwrap();
        let n = stream.read(&mut buf).unwrap();
        let req2 = String::from_utf8_lossy(&buf[..n]).to_ascii_lowercase();
        assert!(req2.contains("if-none-match: \"v1\""), "req2={req2}");
        assert!(req2.contains("if-modified-since: mon, 21 dec 2026 00:00:00 gmt"),
                "req2={req2}");
        stream.write_all(b"HTTP/1.1 304 Not Modified\r\nConnection: close\r\n\r\n")
              .unwrap();
    });

    let url = format!("http://{addr}/list.txt");
    let url_static: &'static str = Box::leak(url.into_boxed_str());
    let subs = [FilterSubscription { name:      "local",
                                     file_name: "01-local.txt",
                                     url:       url_static, }];
    let dir = scratch("conditional-304");

    assert_eq!(refresh_subscriptions_if_stale(&dir, &subs, Duration::from_secs(60)),
               1);
    let list_path = dir.join("01-local.txt");
    assert_eq!(fs::read_to_string(&list_path).unwrap(),
               "! Test list\n||ads.test^\n");
    assert_eq!(read_validators(&dir, "01-local.txt").etag.as_deref(),
               Some("\"v1\""));

    // Force staleness and re-run: server returns 304, content remains intact,
    // mtime refreshes.
    let old = SystemTime::now() - Duration::from_secs(120);
    fs::File::options().write(true)
                       .open(&list_path)
                       .unwrap()
                       .set_modified(old)
                       .unwrap();
    assert_eq!(refresh_subscriptions_if_stale(&dir, &subs, Duration::from_secs(60)),
               0);
    assert_eq!(fs::read_to_string(&list_path).unwrap(),
               "! Test list\n||ads.test^\n");
    assert!(!needs_refresh(&list_path, SystemTime::now(), Duration::from_secs(60)));

    handle.join().unwrap();
    let _ = fs::remove_dir_all(&dir);
}
