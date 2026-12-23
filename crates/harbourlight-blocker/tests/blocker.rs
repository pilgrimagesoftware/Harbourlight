use std::time::{Duration, SystemTime};

use harbourlight_blocker::{
    BlockerError, DEFAULT_REFRESH_INTERVAL, DEFAULT_SUBSCRIPTIONS, FilterEngine, FilterList,
    compile_content_blocking, content_hash, count_block_actions, default_filter_list,
    default_rules, is_stale, parse_filter_list, rule_list_identifier, stale_identifiers,
    validate_subscription_text,
};

#[test]
fn parses_filter_lines_and_skips_comments() {
    let raw = r#"
        ! Title: Test List
        
        ||ads.example.com^
        ! another comment
        @@||ads.example.com/allowed.js
    "#;
    assert_eq!(parse_filter_list(raw),
               vec!["||ads.example.com^", "@@||ads.example.com/allowed.js"]);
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
    let rules = vec!["||ads.example.com^".to_owned(),
                     "@@||ads.example.com/ok.js".to_owned(),];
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

    let named = FilterList { name:  "EasyList (Main)!".to_owned(),
                             rules: vec!["||ads.test^".to_owned()], };
    let id = rule_list_identifier(&named);
    assert!(id.starts_with("app.harbourlight.blocker.easylist-main."));
}

#[test]
fn filter_engine_blocks_matching_requests_and_honors_exceptions() {
    let lists = vec![default_filter_list(),
                     FilterList { name:  "custom".to_owned(),
                                  rules: vec!["||ads.example.com^".to_owned(),
                                              "@@||ads.example.com/ok.js".to_owned(),], },];
    let engine = FilterEngine::from_lists(&lists);
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<FilterEngine>();
    assert!(engine.should_block("https://stats.g.doubleclick.net/dc.js",
                                "https://app.example.org/",
                                "script",
                                "GET",));
    assert!(engine.should_block("https://ads.example.com/banner.js",
                                "https://app.example.org/",
                                "script",
                                "GET",));
    assert!(!engine.should_block("https://ads.example.com/ok.js",
                                 "https://app.example.org/",
                                 "script",
                                 "GET",));
    assert!(!engine.should_block("https://app.example.org/app.js",
                                 "https://app.example.org/",
                                 "script",
                                 "GET",));
}

#[test]
fn stale_identifiers_selects_only_inactive_harbourlight_entries() {
    let existing = vec!["com.apple.WebPrivacy.DefaultContentRuleList".to_owned(),
                        "app.harbourlight.blocker.01-ads.aaaa".to_owned(),
                        "app.harbourlight.blocker.02-local.oldhash".to_owned(),
                        "app.harbourlight.blocker.02-local.newhash".to_owned(),
                        "org.other.blocker.list".to_owned(),];
    let active = vec!["app.harbourlight.blocker.01-ads.aaaa".to_owned(),
                      "app.harbourlight.blocker.02-local.newhash".to_owned(),];
    assert_eq!(stale_identifiers(&existing, &active),
               vec!["app.harbourlight.blocker.02-local.oldhash"]);
}

#[test]
fn default_subscriptions_include_easylist_and_easyprivacy() {
    assert_eq!(DEFAULT_SUBSCRIPTIONS.len(), 2);
    assert_eq!(DEFAULT_SUBSCRIPTIONS[0].file_name, "01-easylist.txt");
    assert_eq!(DEFAULT_SUBSCRIPTIONS[1].file_name, "02-easyprivacy.txt");
    assert!(DEFAULT_SUBSCRIPTIONS.iter()
                                 .all(|s| s.url.starts_with("https://")));
    assert_eq!(DEFAULT_REFRESH_INTERVAL,
               Duration::from_secs(7 * 24 * 60 * 60));
}

#[test]
fn is_stale_respects_max_age_and_clock_skew() {
    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(10_000);
    let max_age = Duration::from_secs(3_600);
    assert!(is_stale(now - max_age, now, max_age));
    assert!(is_stale(now - Duration::from_secs(7_200), now, max_age));
    assert!(!is_stale(now - Duration::from_secs(3_599), now, max_age));
    // Future mtime (clock skew) is treated as fresh.
    assert!(!is_stale(now + Duration::from_secs(60), now, max_age));
}

#[test]
fn validate_subscription_text_accepts_rules_and_rejects_bad_payloads() {
    assert!(validate_subscription_text("! Title: EasyList\n||ads.example.com^\n").is_ok());
    assert!(matches!(validate_subscription_text("   \n\t "),
                     Err(BlockerError::InvalidSubscription(_))));
    assert!(matches!(validate_subscription_text("<!DOCTYPE html><html><body>503</body></html>"),
                     Err(BlockerError::InvalidSubscription(_))));
    assert!(matches!(validate_subscription_text("<html><body>Error</body></html>"),
                     Err(BlockerError::InvalidSubscription(_))));
    assert!(matches!(validate_subscription_text("! only comments\n! nothing else\n"),
                     Err(BlockerError::InvalidSubscription(_))));
}
