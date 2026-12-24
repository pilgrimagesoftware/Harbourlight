use harbourlight_config::{AppConfig, ConfigError, Theme};

const ID: &str = "6f0c1d2e-3a4b-4c5d-8e9f-0a1b2c3d4e5f";

fn doc(name: &str, url: &str) -> String {
    format!(r#"{{"name":"{name}","url":"{url}","profile_id":"{ID}"}}"#)
}

#[test]
fn parses_valid_https_config() {
    let config = AppConfig::from_json(&doc("Mail", "https://mail.example.com/")).unwrap();
    assert_eq!(config.name, "Mail");
    assert_eq!(config.url.host_str(), Some("mail.example.com"));
}

#[test]
fn profile_bytes_match_uuid() {
    let config = AppConfig::from_json(&doc("Mail", "https://mail.example.com/")).unwrap();
    assert_eq!(config.profile_bytes(), *config.profile_id.as_bytes());
}

#[test]
fn rejects_invalid_configs() {
    let cases = [(doc("  ", "https://example.com/"), "empty"),
                 (doc("App", "file:///etc/passwd"), "scheme"),
                 (doc("App", "javascript:alert(1)"), "scheme"),
                 (doc("App", "not a url"), "parse"),
                 ("{}".to_owned(), "parse")];
    for (json, kind) in cases {
        let err = AppConfig::from_json(&json).unwrap_err();
        let matches = match kind {
            "empty" => matches!(err, ConfigError::EmptyName),
            "scheme" => matches!(err, ConfigError::UnsupportedScheme(_)),
            _ => matches!(err, ConfigError::Parse(_)),
        };
        assert!(matches, "{json} gave {err:?}");
    }
}

#[test]
fn parses_theme_with_system_default_and_roundtrips() {
    let default_cfg = AppConfig::from_json(&doc("Mail", "https://mail.example.com/")).unwrap();
    assert_eq!(default_cfg.theme, Theme::System);

    for (raw, expected) in [("system", Theme::System),
                            ("light", Theme::Light),
                            ("dark", Theme::Dark)]
    {
        let json = format!(r#"{{"name":"Mail","url":"https://mail.example.com/","profile_id":"{ID}","theme":"{raw}"}}"#);
        let cfg = AppConfig::from_json(&json).unwrap();
        assert_eq!(cfg.theme, expected);
        assert_eq!(expected.to_string(), raw);
        assert_eq!(raw.parse::<Theme>().unwrap(), expected);
    }

    assert!(matches!("sepia".parse::<Theme>(), Err(ConfigError::InvalidTheme(_))));
    let bad = format!(r#"{{"name":"Mail","url":"https://mail.example.com/","profile_id":"{ID}","theme":"sepia"}}"#);
    assert!(matches!(AppConfig::from_json(&bad), Err(ConfigError::Parse(_))));
}
