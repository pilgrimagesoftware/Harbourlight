//! Converts Adblock Plus filter syntax (EasyList/EasyPrivacy style) into
//! Apple Content Blocking JSON suitable for `WKContentRuleList`.

use adblock::lists::{FilterSet, ParseOptions};
use serde_json::Value;
use thiserror::Error;

/// Optional override file placed beside `harbourlight.json`.
pub const BLOCKLIST_FILE_NAME: &str = "blocklist.txt";

/// Starter ad/tracker rules used when no `blocklist.txt` is supplied.
pub const DEFAULT_RULES: &[&str] = &[
    "||doubleclick.net^",
    "||googlesyndication.com^",
    "||google-analytics.com^",
    "||googletagmanager.com^",
    "||adservice.google.com^",
    "||connect.facebook.net^",
];

/// Compiled content-blocking rules ready for WebKit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledRules {
    pub json: String,
    pub rule_count: usize,
    pub used_filters: usize,
}

#[derive(Debug, Error)]
pub enum BlockerError {
    #[error("failed to convert filter set into content-blocking rules")]
    ConversionFailed,
    #[error("cannot serialize content-blocking JSON: {0}")]
    Serialize(#[from] serde_json::Error),
}

/// Split raw filter-list text into rule lines, skipping blanks and comments.
pub fn parse_filter_list(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('!'))
        .map(str::to_owned)
        .collect()
}

/// Return the built-in starter rules as owned strings.
pub fn default_rules() -> Vec<String> {
    DEFAULT_RULES.iter().map(|s| (*s).to_owned()).collect()
}

/// Compile Adblock Plus rules into Apple Content Blocking JSON.
pub fn compile_content_blocking(rules: &[String]) -> Result<CompiledRules, BlockerError> {
    // `FilterSet::into_content_blocking` requires debug mode (`true`).
    let mut filter_set = FilterSet::new(true);
    let list_text = rules.join("\n");
    filter_set.add_filter_list(list_text, ParseOptions::default());
    let (cb_rules, used_filters) = filter_set
        .into_content_blocking()
        .map_err(|()| BlockerError::ConversionFailed)?;
    let rule_count = cb_rules.len();
    let json = serde_json::to_string(&cb_rules)?;
    Ok(CompiledRules {
        json,
        rule_count,
        used_filters: used_filters.len(),
    })
}

/// Extract a quick summary of rule action counts from compiled JSON.
pub fn count_block_actions(json: &str) -> Result<usize, BlockerError> {
    let values: Vec<Value> = serde_json::from_str(json)?;
    Ok(values
        .iter()
        .filter(|v| v.pointer("/action/type").and_then(Value::as_str) == Some("block"))
        .count())
}
