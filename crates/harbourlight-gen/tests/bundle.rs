use std::fs;
use std::path::{Path, PathBuf};

use harbourlight_config::{AppConfig, CONFIG_FILE_NAME, Theme};
use harbourlight_gen::constants::{
    ICON_FILE_NAME, LINUX_ICON_FILE_STEM, SHELL_EXECUTABLE_NAME, WINDOWS_ICON_FILE_NAME,
    WINDOWS_SHELL_EXECUTABLE_NAME,
};
use harbourlight_gen::{
    GenError, GenOptions, TargetPlatform, derive_bundle_id, generate_app, generate_linux_app,
    generate_macos_bundle, generate_windows_app, render_desktop_entry, sanitize_app_file_name,
};
use url::Url;
use uuid::Uuid;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("hl-gen-{tag}-{}-{}",
                                                std::process::id(),
                                                Uuid::new_v4()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn dummy_shell(dir: &Path) -> PathBuf {
    let shell = dir.join(SHELL_EXECUTABLE_NAME);
    fs::write(&shell, b"#!/bin/sh\nexit 0\n").unwrap();
    shell
}

fn base_opts(dir: &Path, name: &str, url: &str) -> GenOptions {
    GenOptions { name:       name.to_owned(),
                 url:        Url::parse(url).unwrap(),
                 shell_bin:  dummy_shell(dir),
                 output_dir: dir.join("out"),
                 icon:       None,
                 blocklists: None,
                 bundle_id:  None,
                 profile_id: Some(Uuid::parse_str("6f0c1d2e-3a4b-4c5d-8e9f-0a1b2c3d4e5f").unwrap()),
                 theme:      Theme::System,
                 sign:       false,
                 overwrite:  false, }
}

#[test]
fn derives_safe_bundle_ids() {
    assert_eq!(derive_bundle_id("FastMail & Calendar!"),
               "app.harbourlight.generated.fastmail-calendar");
    assert_eq!(derive_bundle_id("!!!"), "app.harbourlight.generated.app");
    assert_eq!(derive_bundle_id("  Slack  "),
               "app.harbourlight.generated.slack");
}

#[test]
fn sanitizes_app_file_names() {
    assert_eq!(sanitize_app_file_name("a/b\\c:d"), "abcd");
    assert_eq!(sanitize_app_file_name("  ...  "), "Harbourlight App");
    assert_eq!(sanitize_app_file_name("My Mail"), "My Mail");
}

#[test]
fn generates_expected_bundle_layout_and_escaped_plist() {
    let dir = scratch("layout");
    let opts = base_opts(&dir, "Mail & Calendar", "https://mail.example.com/");
    let app = generate_macos_bundle(&opts).unwrap();

    assert_eq!(app, dir.join("out").join("Mail & Calendar.app"));
    let exe = app.join("Contents/MacOS").join(SHELL_EXECUTABLE_NAME);
    assert!(exe.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(fs::metadata(&exe).unwrap().permissions().mode() & 0o111, 0);
    }

    let cfg_raw =
        fs::read_to_string(app.join("Contents/Resources").join(CONFIG_FILE_NAME)).unwrap();
    let cfg = AppConfig::from_json(&cfg_raw).unwrap();
    assert_eq!(cfg.name, "Mail & Calendar");
    assert_eq!(cfg.url.as_str(), "https://mail.example.com/");
    assert_eq!(cfg.profile_id, opts.profile_id.unwrap());

    let plist = fs::read_to_string(app.join("Contents/Info.plist")).unwrap();
    assert!(plist.contains("<string>Mail &amp; Calendar</string>"));
    assert!(plist.contains("<string>app.harbourlight.generated.mail-calendar</string>"));
    assert!(plist.contains("<key>CFBundleInfoDictionaryVersion</key>"));
    assert!(plist.contains("<string>6.0</string>"));
    assert!(plist.contains("<key>CSResourcesFileMapped</key>"));
    assert!(plist.contains("<string>14.0</string>"));
    assert!(!plist.contains("CFBundleIconFile"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn copies_icns_icon_and_sets_plist_key() {
    let dir = scratch("icns");
    let icon = dir.join("custom.icns");
    fs::write(&icon, b"icns-stub").unwrap();
    let mut opts = base_opts(&dir, "Docs", "https://docs.example.com/");
    opts.icon = Some(icon);

    let app = generate_macos_bundle(&opts).unwrap();
    assert_eq!(fs::read(app.join("Contents/Resources").join(ICON_FILE_NAME)).unwrap(),
               b"icns-stub");
    let plist = fs::read_to_string(app.join("Contents/Info.plist")).unwrap();
    assert!(plist.contains("<key>CFBundleIconFile</key>"));
    assert!(plist.contains("<string>AppIcon</string>"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn refuses_overwrite_by_default_and_allows_explicit_overwrite() {
    let dir = scratch("overwrite");
    let mut opts = base_opts(&dir, "Chat", "https://chat.example.com/");
    let first = generate_macos_bundle(&opts).unwrap();
    assert!(matches!(generate_macos_bundle(&opts), Err(GenError::OutputExists(_))));

    opts.overwrite = true;
    opts.url = Url::parse("https://chat2.example.com/").unwrap();
    let second = generate_macos_bundle(&opts).unwrap();
    assert_eq!(first, second);
    let cfg_raw =
        fs::read_to_string(second.join("Contents/Resources").join(CONFIG_FILE_NAME)).unwrap();
    assert_eq!(AppConfig::from_json(&cfg_raw).unwrap().url.as_str(),
               "https://chat2.example.com/");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn rejects_invalid_inputs() {
    let dir = scratch("invalid");

    let mut bad_url = base_opts(&dir, "App", "file:///etc/passwd");
    bad_url.url = Url::parse("file:///etc/passwd").unwrap();
    assert!(matches!(generate_macos_bundle(&bad_url), Err(GenError::Config(_))));

    let bad_name = base_opts(&dir, "   ", "https://example.com/");
    assert!(matches!(generate_macos_bundle(&bad_name), Err(GenError::Config(_))));

    let mut missing_shell = base_opts(&dir, "App", "https://example.com/");
    missing_shell.shell_bin = dir.join("does-not-exist");
    assert!(matches!(generate_macos_bundle(&missing_shell),
                     Err(GenError::ShellNotFound(_))));

    let mut bad_bundle_id = base_opts(&dir, "App", "https://example.com/");
    bad_bundle_id.bundle_id = Some("bad id/with spaces".to_owned());
    assert!(matches!(generate_macos_bundle(&bad_bundle_id),
                     Err(GenError::InvalidBundleId(_))));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bundles_only_txt_blocklists_and_rejects_missing_or_empty_dirs() {
    let dir = scratch("blocklists");
    let lists_dir = dir.join("lists");
    fs::create_dir_all(&lists_dir).unwrap();
    fs::write(lists_dir.join("01-easylist.txt"), "||ads.test^\n").unwrap();
    fs::write(lists_dir.join("02-privacy.txt"), "||track.test^\n").unwrap();
    fs::write(lists_dir.join("README.md"), "ignored").unwrap();

    let mut opts = base_opts(&dir, "Blocked", "https://blocked.example.com/");
    opts.blocklists = Some(lists_dir);
    let app = generate_macos_bundle(&opts).unwrap();
    let bundled = app.join("Contents/Resources/blocklists");
    assert!(bundled.join("01-easylist.txt").is_file());
    assert!(bundled.join("02-privacy.txt").is_file());
    assert!(!bundled.join("README.md").exists());

    let mut missing = base_opts(&dir, "Missing", "https://missing.example.com/");
    missing.blocklists = Some(dir.join("nope"));
    assert!(matches!(generate_macos_bundle(&missing),
                     Err(GenError::BlocklistsNotFound(_))));

    let empty_dir = dir.join("empty-lists");
    fs::create_dir_all(&empty_dir).unwrap();
    fs::write(empty_dir.join("notes.md"), "no txt here").unwrap();
    let mut empty = base_opts(&dir, "Empty", "https://empty.example.com/");
    empty.blocklists = Some(empty_dir);
    assert!(matches!(generate_macos_bundle(&empty),
                     Err(GenError::NoBlocklists(_))));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn renders_escaped_desktop_entry() {
    let entry = render_desktop_entry("Mail & Notes\nLine2",
                                     Path::new("/home/user/My Apps/100%/$mail/harbourlight-shell"),
                                     Some(Path::new("/home/user/My Apps/icon.png")),
                                     "app.harbourlight.generated.mail");
    assert!(entry.contains("Type=Application\n"));
    assert!(entry.contains("Name=Mail & Notes\\nLine2\n"));
    assert!(entry.contains("Exec=\"/home/user/My Apps/100%%/\\$mail/harbourlight-shell\"\n"));
    assert!(entry.contains("StartupWMClass=app.harbourlight.generated.mail\n"));
    assert!(entry.contains("Icon=/home/user/My Apps/icon.png\n"));
}

#[test]
fn generates_linux_app_with_icon_blocklists_and_desktop_entry() {
    let dir = scratch("linux");
    let icon = dir.join("app.png");
    fs::write(&icon, b"png-stub").unwrap();
    let lists_dir = dir.join("lists");
    fs::create_dir_all(&lists_dir).unwrap();
    fs::write(lists_dir.join("01-ads.txt"), "||ads.test^\n").unwrap();

    let mut opts = base_opts(&dir, "Mail App", "https://mail.example.com/");
    opts.icon = Some(icon);
    opts.blocklists = Some(lists_dir);
    let app = generate_app(&opts, TargetPlatform::Linux).unwrap();

    assert_eq!(app, dir.join("out").join("Mail App"));
    let exe = app.join(SHELL_EXECUTABLE_NAME);
    assert!(exe.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_ne!(fs::metadata(&exe).unwrap().permissions().mode() & 0o111, 0);
    }
    assert!(app.join(CONFIG_FILE_NAME).is_file());
    assert_eq!(fs::read(app.join(format!("{LINUX_ICON_FILE_STEM}.png"))).unwrap(),
               b"png-stub");
    assert!(app.join("blocklists/01-ads.txt").is_file());

    let desktop_path = app.join("app.harbourlight.generated.mail-app.desktop");
    let desktop = fs::read_to_string(&desktop_path).unwrap();
    assert!(desktop.contains("Name=Mail App\n"));
    assert!(desktop.contains(SHELL_EXECUTABLE_NAME));
    assert!(desktop.contains(&format!("{LINUX_ICON_FILE_STEM}.png")));

    let mut bad_icon = base_opts(&dir, "BadIcon", "https://example.com/");
    let icns = dir.join("bad.icns");
    fs::write(&icns, b"icns").unwrap();
    bad_icon.icon = Some(icns);
    assert!(matches!(generate_linux_app(&bad_icon),
                     Err(GenError::UnsupportedIconFormat(_))));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn generates_windows_app_with_ico_and_blocklists() {
    let dir = scratch("windows");
    let icon = dir.join("app.ico");
    fs::write(&icon, b"ico-stub").unwrap();
    let lists_dir = dir.join("lists");
    fs::create_dir_all(&lists_dir).unwrap();
    fs::write(lists_dir.join("01-ads.txt"), "||ads.test^\n").unwrap();

    let mut opts = base_opts(&dir, "Mail Win", "https://mail.example.com/");
    opts.icon = Some(icon);
    opts.blocklists = Some(lists_dir);
    let app = generate_app(&opts, TargetPlatform::Windows).unwrap();

    assert_eq!(app, dir.join("out").join("Mail Win"));
    assert!(app.join(WINDOWS_SHELL_EXECUTABLE_NAME).is_file());
    assert!(app.join(CONFIG_FILE_NAME).is_file());
    assert_eq!(fs::read(app.join(WINDOWS_ICON_FILE_NAME)).unwrap(),
               b"ico-stub");
    assert!(app.join("blocklists/01-ads.txt").is_file());
    #[cfg(target_os = "windows")]
    assert!(app.join("Mail Win.lnk").is_file());

    let mut bad_icon = base_opts(&dir, "BadWin", "https://example.com/");
    let png = dir.join("bad.png");
    fs::write(&png, b"png").unwrap();
    bad_icon.icon = Some(png);
    assert!(matches!(generate_windows_app(&bad_icon),
                     Err(GenError::UnsupportedIconFormat(_))));

    let _ = fs::remove_dir_all(&dir);
}
