use harbourlight_blocker::{
    FilterEngine, FilterList, compile_content_blocking, content_hash, count_block_actions,
    default_filter_list, default_rules, parse_filter_list, rule_list_identifier, stale_identifiers,
};

#[test]
fn parses_filter_lines_and_skips_comments() {
    let raw = r#"
        ! Title: Test List
        
        ||ads.example.com^
        ! another comment
        @@||ads.example.com/allowed.js
    "#;
    assert_eq!(
        parse_filter_list(raw),
        vec!["||ads.example.com^", "@@||ads.example.com/allowed.js"]
    );
}

#[test]
fn compiles_default_rules_into_apple_content_blocking_json() {
    let rules = default_rules();
    let compiled = compile_content_blocking(&rules).unwrap();
    assert!(compiled.rule_count >= rules.len());
    assert!(compiled.used_filters >= rules.len());
    assert!(compiled.json.contains("doubleclick"));
    assert_eq!(count_block_actions(&compiled.json).unwrap(), rules.len());
    assert!(compiled.rule_count >= rules.len());
}

#[test]
fn supports_exception_rules() {
    let rules = vec![
        "||ads.example.com^".to_owned(),
        "@@||ads.example.com/ok.js".to_owned(),
    ];
    let compiled = compile_content_blocking(&rules).unwrap();
    assert!(compiled.json.contains("ignore-previous-rules"));
    assert!(compiled.rule_count >= 2);
}

#[test]
fn empty_rule_list_compiles_to_empty_array() {
    let compiled = compile_content_blocking(&[]).unwrap();
    assert_eq!(compiled.rule_count, 0);
    assert_eq!(compiled.json, "[]");
}

#[test]
fn rule_list_identifier_is_stable_and_tracks_content() {
    let a = default_filter_list();
    let b = default_filter_list();
    assert_eq!(rule_list_identifier(&a), rule_list_identifier(&b));
    assert_eq!(content_hash(&a.rules).len(), 64);

    let mut modified = a.clone();
    modified.rules.push("||tracker.example^".to_owned());
    assert_ne!(rule_list_identifier(&a), rule_list_identifier(&modified));

    let named = FilterList {
        name: "EasyList (Main)!".to_owned(),
        rules: vec!["||ads.test^".to_owned()],
    };
    let id = rule_list_identifier(&named);
    assert!(id.starts_with("app.harbourlight.blocker.easylist-main."));
}

#[test]
fn filter_engine_blocks_matching_requests_and_honors_exceptions() {
    let lists = vec![
        default_filter_list(),
        FilterList {
            name: "custom".to_owned(),
            rules: vec![
                "||ads.example.com^".to_owned(),
                "@@||ads.example.com/ok.js".to_owned(),
            ],
        },
    ];
    let engine = FilterEngine::from_lists(&lists);
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<FilterEngine>();
    assert!(engine.should_block(
        "https://stats.g.doubleclick.net/dc.js",
        "https://app.example.org/",
        "script",
        "GET",
    ));
    assert!(engine.should_block(
        "https://ads.example.com/banner.js",
        "https://app.example.org/",
        "script",
        "GET",
    ));
    assert!(!engine.should_block(
        "https://ads.example.com/ok.js",
        "https://app.example.org/",
        "script",
        "GET",
    ));
    assert!(!engine.should_block(
        "https://app.example.org/app.js",
        "https://app.example.org/",
        "script",
        "GET",
    ));
}

#[test]
fn stale_identifiers_selects_only_inactive_harbourlight_entries() {
    let existing = vec![
        "com.apple.WebPrivacy.DefaultContentRuleList".to_owned(),
        "app.harbourlight.blocker.01-ads.aaaa".to_owned(),
        "app.harbourlight.blocker.02-local.oldhash".to_owned(),
        "app.harbourlight.blocker.02-local.newhash".to_owned(),
        "org.other.blocker.list".to_owned(),
    ];
    let active = vec![
        "app.harbourlight.blocker.01-ads.aaaa".to_owned(),
        "app.harbourlight.blocker.02-local.newhash".to_owned(),
    ];
    assert_eq!(
        stale_identifiers(&existing, &active),
        vec!["app.harbourlight.blocker.02-local.oldhash"]
    );
}
