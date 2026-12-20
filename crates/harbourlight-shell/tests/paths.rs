use std::fs;
use std::path::{Path, PathBuf};

use harbourlight_shell::{ShellError, data_directory, load_config};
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
    let cases = [
        ("beside", "harbourlight.json"),
        ("bundle", "../Resources/harbourlight.json"),
    ];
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
    assert!(matches!(
        load_config(&exe_dir),
        Err(ShellError::ConfigNotFound)
    ));
}

#[test]
fn data_directory_is_keyed_by_profile_id() {
    let id = Uuid::parse_str(ID).unwrap();
    let path = data_directory(Path::new("/data"), &id);
    assert_eq!(path, Path::new(&format!("/data/Harbourlight/{ID}")));
}
