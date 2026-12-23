//! Converts Adblock Plus filter syntax (EasyList/EasyPrivacy style) into
//! Apple Content Blocking JSON suitable for `WKContentRuleList`.

pub mod subscriptions;

use adblock::engine::Engine;
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;
use serde_json::Value;
use sha2::{Digest, Sha256};
pub use subscriptions::{
    DEFAULT_REFRESH_INTERVAL, DEFAULT_SUBSCRIPTIONS, FilterSubscription, is_stale,
    validate_subscription_text,
};
use thiserror::Error;

/// Optional single-file override placed beside `harbourlight.json`.
pub const BLOCKLIST_FILE_NAME: &str = "blocklist.txt";

/// Optional directory of separate `.txt` filter lists placed beside
/// `harbourlight.json` (each compiled into its own `WKContentRuleList`).
pub const BLOCKLISTS_DIR_NAME: &str = "blocklists";

/// Prefix for `WKContentRuleListStore` cache identifiers.
pub const RULE_LIST_ID_PREFIX: &str = "app.harbourlight.blocker";

/// Starter ad/tracker rules used when no custom filter list is supplied.
pub const DEFAULT_RULES: &[&str] = &["||doubleclick.net^",
                                     "||googlesyndication.com^",
                                     "||google-analytics.com^",
                                     "||googletagmanager.com^",
                                     "||adservice.google.com^",
                                     "||connect.facebook.net^"];

/// A single named filter list compiled into its own platform content blocker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilterList {
    pub name:  String,
    pub rules: Vec<String>,
}

/// Compiled content-blocking rules ready for WebKit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledRules {
    pub json:         String,
    pub rule_count:   usize,
    pub used_filters: usize,
}

#[derive(Debug, Error)]
pub enum BlockerError {
    #[error("failed to convert filter set into content-blocking rules")]
    ConversionFailed,
    #[error("cannot serialize content-blocking JSON: {0}")]
    Serialize(#[from] serde_json::Error),
    #[error("invalid filter subscription: {0}")]
    InvalidSubscription(String),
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

/// Return the built-in starter list as a single named `FilterList`.
pub fn default_filter_list() -> FilterList {
    FilterList { name:  "default".to_owned(),
                 rules: default_rules(), }
}

/// Normalize a list name into an ASCII slug for cache identifiers.
fn slugify(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        }
        else if !slug.is_empty() && !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    let trimmed = slug.trim_matches('-');
    if trimmed.is_empty() {
        "list".to_owned()
    }
    else {
        trimmed.to_owned()
    }
}

/// Compute a stable SHA-256 hex digest over the list rules.
pub fn content_hash(rules: &[String]) -> String {
    let mut hasher = Sha256::new();
    for rule in rules {
        hasher.update(rule.as_bytes());
        hasher.update(b"\n");
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex
}

/// Build a stable `WKContentRuleListStore` identifier keyed on list name and
/// rule content hash so compiled lists are reused until rules change.
pub fn rule_list_identifier(list: &FilterList) -> String {
    let slug = slugify(&list.name);
    let hash = content_hash(&list.rules);
    format!("{RULE_LIST_ID_PREFIX}.{slug}.{}", &hash[..16])
}

/// Return cached Harbourlight rule-list identifiers that are no longer active.
/// Identifiers outside `RULE_LIST_ID_PREFIX` (such as Apple system rule lists)
/// are never returned.
pub fn stale_identifiers(existing: &[String], active: &[String]) -> Vec<String> {
    let prefix = format!("{RULE_LIST_ID_PREFIX}.");
    existing.iter()
            .filter(|id| id.starts_with(&prefix) && !active.contains(id))
            .cloned()
            .collect()
}

/// Compile Adblock Plus rules into Apple Content Blocking JSON.
pub fn compile_content_blocking(rules: &[String]) -> Result<CompiledRules, BlockerError> {
    // `FilterSet::into_content_blocking` requires debug mode (`true`).
    let mut filter_set = FilterSet::new(true);
    let list_text = rules.join("\n");
    filter_set.add_filter_list(list_text, ParseOptions::default());
    let (cb_rules, used_filters) = filter_set.into_content_blocking()
                                             .map_err(|()| BlockerError::ConversionFailed)?;
    let rule_count = cb_rules.len();
    let json = serde_json::to_string(&cb_rules)?;
    Ok(CompiledRules { json,
                       rule_count,
                       used_filters: used_filters.len() })
}

/// Extract a quick summary of rule action counts from compiled JSON.
pub fn count_block_actions(json: &str) -> Result<usize, BlockerError> {
    let values: Vec<Value> = serde_json::from_str(json)?;
    Ok(values.iter()
             .filter(|v| v.pointer("/action/type").and_then(Value::as_str) == Some("block"))
             .count())
}

/// Cross-platform request-matching engine (used on Windows inside
/// `WebResourceRequested`, where no native content-rule compiler exists).
pub struct FilterEngine {
    inner: Engine,
}

impl FilterEngine {
    /// Compile one or more `FilterList`s into a matching engine.
    pub fn from_lists(lists: &[FilterList]) -> Self {
        let mut filter_set = FilterSet::new(false);
        for list in lists {
            let list_text = list.rules.join("\n");
            filter_set.add_filter_list(list_text, ParseOptions::default());
        }
        Self { inner: Engine::new_with_filter_set(filter_set), }
    }

    /// Return `true` when the request matches a blocking rule without a
    /// matching exception. Unparseable URLs are allowed.
    pub fn should_block(&self, url: &str, source_url: &str, request_type: &str, method: &str)
                        -> bool {
        let Ok(request) = Request::new(url, source_url, request_type, method)
        else {
            return false;
        };
        self.inner.check_network_request(&request).should_block()
    }
}
