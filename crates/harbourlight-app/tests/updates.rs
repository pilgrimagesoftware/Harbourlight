use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};

use harbourlight_app::constants::LATEST_RELEASE_PAGE_URL;
use harbourlight_app::registry::UpdateFrequency;
use harbourlight_app::updates::{
    InstallMethod, UpdateError, detect_install_method_with_roots, fetch_latest_release,
    is_allowed_release_url, is_check_due, is_update_available, parse_release_json, parse_version,
};
use uuid::Uuid;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hl-updates-{tag}-{}", Uuid::new_v4()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn parses_stable_versions_and_compares_updates() {
    assert_eq!(parse_version("0.5.0"), Some((0, 5, 0)));
    assert_eq!(parse_version("v1.2.3"), Some((1, 2, 3)));
    assert_eq!(parse_version("  V0.6.1+build.4  "), Some((0, 6, 1)));
    assert_eq!(parse_version("0.6.0-rc.1"), None);
    assert_eq!(parse_version("0.6"), None);
    assert_eq!(parse_version("v0.6.0.1"), None);
    assert_eq!(parse_version("latest"), None);

    assert!(is_update_available("0.5.0", "0.5.1"));
    assert!(is_update_available("0.5.0", "v0.6.0"));
    assert!(!is_update_available("0.5.0", "0.5.0"));
    assert!(!is_update_available("0.6.0", "0.5.9"));
    assert!(!is_update_available("0.5.0", "0.6.0-beta.1"));
}

#[test]
fn parses_release_json_and_validates_urls() {
    let ok = parse_release_json(
        r#"{"tag_name":"v0.6.0","name":"Harbourlight 0.6.0","html_url":"https://github.com/pilgrimagesoftware/Harbourlight/releases/tag/v0.6.0"}"#,
    )
    .unwrap();
    assert_eq!(ok.version, "0.6.0");
    assert_eq!(ok.name.as_deref(), Some("Harbourlight 0.6.0"));
    assert_eq!(ok.html_url,
               "https://github.com/pilgrimagesoftware/Harbourlight/releases/tag/v0.6.0");

    // Untrusted html_url falls back to the official latest release page.
    let fallback = parse_release_json(
        r#"{"tag_name":"v0.6.0","html_url":"https://evil.example.com/Harbourlight"}"#,
    )
    .unwrap();
    assert_eq!(fallback.html_url, LATEST_RELEASE_PAGE_URL);

    let err = parse_release_json(r#"{"tag_name":"v0.6.0-rc1"}"#);
    assert!(matches!(err, Err(UpdateError::InvalidVersion(_))));
}

#[test]
fn allows_only_harbourlight_github_release_urls() {
    assert!(is_allowed_release_url(LATEST_RELEASE_PAGE_URL));
    assert!(is_allowed_release_url("https://github.com/pilgrimagesoftware/Harbourlight/releases/tag/v0.6.0"));
    assert!(!is_allowed_release_url("http://github.com/pilgrimagesoftware/Harbourlight/releases/latest"));
    assert!(!is_allowed_release_url("https://github.com/pilgrimagesoftware/Harbourlight/releases-evil/x"));
    assert!(!is_allowed_release_url("https://user:pass@github.com/pilgrimagesoftware/Harbourlight/releases/latest"));
    assert!(!is_allowed_release_url("https://github.com/other/repo/releases/latest"));
    assert!(!is_allowed_release_url("file:///Applications/Harbourlight.app"));
}

#[test]
fn detects_homebrew_only_for_installed_bundles_with_caskroom() {
    let cask = scratch("caskroom");
    let apps = Path::new("/Applications");
    let user_apps = Path::new("/Users/test/Applications");
    let bundle_exe = Path::new("/Applications/Harbourlight.app/Contents/MacOS/harbourlight-app");
    let user_exe =
        Path::new("/Users/test/Applications/Harbourlight.app/Contents/MacOS/harbourlight-app");
    let dev_exe = Path::new("/Users/test/Code/target/debug/harbourlight-app");

    assert_eq!(detect_install_method_with_roots(bundle_exe, &[apps, user_apps], &[&cask]),
               InstallMethod::Homebrew);
    assert_eq!(detect_install_method_with_roots(user_exe, &[apps, user_apps], &[&cask]),
               InstallMethod::Homebrew);
    assert_eq!(detect_install_method_with_roots(dev_exe, &[apps, user_apps], &[&cask]),
               InstallMethod::Direct);

    let missing = cask.join("does-not-exist");
    assert_eq!(detect_install_method_with_roots(bundle_exe, &[apps, user_apps], &[&missing]),
               InstallMethod::Direct);

    let _ = fs::remove_dir_all(&cask);
}

#[test]
fn respects_update_check_enabled_and_frequency() {
    let daily = UpdateFrequency::Daily;
    let weekly = UpdateFrequency::Weekly;
    let monthly = UpdateFrequency::Monthly;

    // Disabled never runs automatically, even with no prior check.
    assert!(!is_check_due(None, 1_000, false, daily));
    assert!(!is_check_due(Some(0), 10_000_000, false, daily));

    // Enabled runs immediately when never checked before.
    assert!(is_check_due(None, 1_000, true, daily));

    // Respects each configured interval boundary.
    for freq in [daily, weekly, monthly] {
        let interval = freq.interval_secs();
        assert!(!is_check_due(Some(1_000), 1_000 + interval - 1, true, freq));
        assert!(is_check_due(Some(1_000), 1_000 + interval, true, freq));
    }

    // Frequency parses case-insensitively and rejects unknown values.
    assert_eq!("Weekly".parse::<UpdateFrequency>().unwrap(), weekly);
    assert_eq!(monthly.to_string(), "monthly");
    assert!("hourly".parse::<UpdateFrequency>().is_err());
}

#[test]
fn fetches_release_metadata_from_local_server() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let body = r#"{"tag_name":"v0.7.0","name":"v0.7.0","html_url":"https://github.com/pilgrimagesoftware/Harbourlight/releases/tag/v0.7.0"}"#;

    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut buf = [0u8; 1024];
        let _ = stream.read(&mut buf);
        let response = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                               body.len(),
                               body);
        stream.write_all(response.as_bytes()).unwrap();
    });

    let url = format!("http://{addr}/releases/latest");
    let info = fetch_latest_release(&url).unwrap();
    handle.join().unwrap();

    assert_eq!(info.tag_name, "v0.7.0");
    assert_eq!(info.version, "0.7.0");
    assert_eq!(info.html_url,
               "https://github.com/pilgrimagesoftware/Harbourlight/releases/tag/v0.7.0");
}
