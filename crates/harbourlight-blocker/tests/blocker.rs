use harbourlight_blocker::{
    compile_content_blocking, count_block_actions, default_rules, parse_filter_list,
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
