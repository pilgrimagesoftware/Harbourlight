//! Metadata and validation helpers for remotely updated filter-list
//! subscriptions (EasyList, EasyPrivacy).

use std::time::{Duration, SystemTime};

use crate::{BlockerError, parse_filter_list};

/// Default interval between background subscription refreshes (7 days).
pub const DEFAULT_REFRESH_INTERVAL: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// A remote Adblock Plus filter-list subscription.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilterSubscription {
    pub name:      &'static str,
    pub file_name: &'static str,
    pub url:       &'static str,
}

/// Default subscriptions fetched on demand into the shared user-data
/// `blocklists/` directory.
pub const DEFAULT_SUBSCRIPTIONS: &[FilterSubscription] = &[FilterSubscription { name:      "easylist",
                                                                                file_name: "01-easylist.txt",
                                                                                url:       "https://easylist.to/easylist/easylist.txt", },
                                                           FilterSubscription { name:      "easyprivacy",
                                                                                file_name: "02-easyprivacy.txt",
                                                                                url:       "https://easylist.to/easylist/easyprivacy.txt", }];

/// Return `true` when a cached subscription modified at `modified` is at least
/// `max_age` older than `now`. Future timestamps (clock skew) are treated as
/// fresh to avoid repeated downloads.
pub fn is_stale(modified: SystemTime, now: SystemTime, max_age: Duration) -> bool {
    now.duration_since(modified)
       .map(|age| age >= max_age)
       .unwrap_or(false)
}

/// Reject empty downloads, HTML error pages, and payloads containing zero
/// filter rules before replacing a cached subscription file.
pub fn validate_subscription_text(text: &str) -> Result<(), BlockerError> {
    let trimmed = text.trim_start();
    if trimmed.is_empty() {
        return Err(BlockerError::InvalidSubscription("downloaded list is empty".to_owned()));
    }
    let head = trimmed.as_bytes();
    let starts_with_ci = |prefix: &[u8]| {
        head.len() >= prefix.len() && head[..prefix.len()].eq_ignore_ascii_case(prefix)
    };
    if starts_with_ci(b"<!doctype") || starts_with_ci(b"<html") {
        return Err(BlockerError::InvalidSubscription(
            "downloaded payload appears to be HTML".to_owned(),
        ));
    }
    if parse_filter_list(trimmed).is_empty() {
        return Err(BlockerError::InvalidSubscription(
            "downloaded list contains no filter rules".to_owned(),
        ));
    }
    Ok(())
}
