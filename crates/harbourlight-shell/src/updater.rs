//! Background fetcher for shared EasyList and EasyPrivacy filter lists.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use harbourlight_blocker::{
    BlockerError, DEFAULT_REFRESH_INTERVAL, DEFAULT_SUBSCRIPTIONS, FilterSubscription, is_stale,
    validate_subscription_text,
};
use thiserror::Error;
use uuid::Uuid;

/// Hard cap on downloaded subscription bodies (32 MiB).
pub const MAX_SUBSCRIPTION_BYTES: usize = 32 * 1024 * 1024;

/// Per-request HTTP timeout for subscription refreshes.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Error)]
pub enum UpdateError {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("response exceeds maximum size of {MAX_SUBSCRIPTION_BYTES} bytes")]
    TooLarge,
    #[error("response is not valid UTF-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
    #[error(transparent)]
    Invalid(#[from] BlockerError),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Return `true` when `path` is missing, unreadable, or older than `max_age`.
pub fn needs_refresh(path: &Path, now: SystemTime, max_age: Duration) -> bool {
    let Ok(meta) = fs::metadata(path)
    else {
        return true;
    };
    let Ok(modified) = meta.modified()
    else {
        return true;
    };
    is_stale(modified, now, max_age)
}

/// Read up to `limit` bytes from `reader`, returning `UpdateError::TooLarge`
/// if more bytes are available.
pub fn read_bounded(reader: impl Read, limit: usize) -> Result<Vec<u8>, UpdateError> {
    let mut buf = Vec::new();
    let max_read = (limit as u64).saturating_add(1);
    reader.take(max_read).read_to_end(&mut buf)?;
    if buf.len() > limit {
        return Err(UpdateError::TooLarge);
    }
    Ok(buf)
}

/// Write `contents` to a sibling temporary file and atomically rename it into
/// `dir/<file_name>`.
pub fn write_atomic(dir: &Path, file_name: &str, contents: &str)
                    -> Result<PathBuf, std::io::Error> {
    fs::create_dir_all(dir)?;
    let target = dir.join(file_name);
    let tmp = dir.join(format!(".{file_name}.tmp-{}", Uuid::new_v4()));
    let write_res = (|| -> Result<(), std::io::Error> {
        let mut file = File::create(&tmp)?;
        file.write_all(contents.as_bytes())?;
        file.flush()?;
        Ok(())
    })();
    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    if let Err(err) = fs::rename(&tmp, &target) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(target)
}

/// Saved HTTP cache validators for conditional subscription refreshes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CacheValidators {
    pub etag:          Option<String>,
    pub last_modified: Option<String>,
}

/// Outcome of a conditional subscription fetch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchResult {
    NotModified {
        validators: CacheValidators,
    },
    Updated {
        text:       String,
        validators: CacheValidators,
    },
}

/// Sidecar filename storing HTTP validators for `file_name`.
pub fn meta_file_name(file_name: &str) -> String {
    format!(".{file_name}.meta")
}

fn sanitize_header_value(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.contains(['\r', '\n']) {
        return None;
    }
    Some(trimmed.to_owned())
}

/// Parse a sidecar validator file (`etag=...` / `last-modified=...`).
pub fn parse_validators(raw: &str) -> CacheValidators {
    let mut out = CacheValidators::default();
    for line in raw.lines() {
        if let Some(val) = line.strip_prefix("etag=") {
            out.etag = sanitize_header_value(val);
        }
        else if let Some(val) = line.strip_prefix("last-modified=") {
            out.last_modified = sanitize_header_value(val);
        }
    }
    out
}

/// Serialise cache validators into sidecar file format.
pub fn format_validators(validators: &CacheValidators) -> String {
    let mut out = String::new();
    if let Some(etag) = validators.etag.as_deref().and_then(sanitize_header_value) {
        out.push_str("etag=");
        out.push_str(&etag);
        out.push('\n');
    }
    if let Some(lm) = validators.last_modified
                                .as_deref()
                                .and_then(sanitize_header_value)
    {
        out.push_str("last-modified=");
        out.push_str(&lm);
        out.push('\n');
    }
    out
}

/// Load saved validators only when the corresponding list file exists (so a
/// deleted list never triggers `304 Not Modified`).
pub fn read_validators(dir: &Path, file_name: &str) -> CacheValidators {
    if !dir.join(file_name).is_file() {
        return CacheValidators::default();
    }
    let Ok(raw) = fs::read_to_string(dir.join(meta_file_name(file_name)))
    else {
        return CacheValidators::default();
    };
    parse_validators(&raw)
}

fn write_validators(dir: &Path, file_name: &str, validators: &CacheValidators)
                    -> Result<(), std::io::Error> {
    let meta_name = meta_file_name(file_name);
    let encoded = format_validators(validators);
    if encoded.is_empty() {
        let _ = fs::remove_file(dir.join(meta_name));
        return Ok(());
    }
    write_atomic(dir, &meta_name, &encoded)?;
    Ok(())
}

fn touch_file(path: &Path) -> Result<(), std::io::Error> {
    let file = File::options().write(true).open(path)?;
    file.set_modified(SystemTime::now())
}

fn extract_validators(headers: &reqwest::header::HeaderMap, fallback: &CacheValidators)
                      -> CacheValidators {
    let header_str = |name: reqwest::header::HeaderName| {
        headers.get(name)
               .and_then(|v| v.to_str().ok())
               .and_then(sanitize_header_value)
    };
    CacheValidators { etag:          header_str(reqwest::header::ETAG).or_else(|| {
                                                                          fallback.etag.clone()
                                                                      }),
                      last_modified:
                          header_str(reqwest::header::LAST_MODIFIED).or_else(|| {
                                                                        fallback.last_modified
                                                                                .clone()
                                                                    }), }
}

/// Perform a conditional GET using saved `ETag` and `Last-Modified` values.
pub fn fetch_subscription_conditional(client: &reqwest::blocking::Client,
                                      sub: &FilterSubscription, prev: &CacheValidators)
                                      -> Result<FetchResult, UpdateError> {
    let mut req = client.get(sub.url);
    if let Some(etag) = prev.etag.as_deref() {
        req = req.header(reqwest::header::IF_NONE_MATCH, etag);
    }
    if let Some(lm) = prev.last_modified.as_deref() {
        req = req.header(reqwest::header::IF_MODIFIED_SINCE, lm);
    }
    let response = req.send()?;
    if response.status() == reqwest::StatusCode::NOT_MODIFIED {
        let validators = extract_validators(response.headers(), prev);
        return Ok(FetchResult::NotModified { validators });
    }
    let response = response.error_for_status()?;
    let validators = extract_validators(response.headers(), &CacheValidators::default());
    let bytes = read_bounded(response, MAX_SUBSCRIPTION_BYTES)?;
    let text = String::from_utf8(bytes)?;
    validate_subscription_text(&text)?;
    Ok(FetchResult::Updated { text, validators })
}

/// Download and validate a single filter-list subscription unconditionally.
pub fn fetch_subscription(client: &reqwest::blocking::Client, sub: &FilterSubscription)
                          -> Result<String, UpdateError> {
    match fetch_subscription_conditional(client, sub, &CacheValidators::default())? {
        FetchResult::Updated { text, .. } => Ok(text),
        FetchResult::NotModified { .. } => Err(UpdateError::Invalid(
            BlockerError::InvalidSubscription("unexpected 304 Not Modified".to_owned()),
        )),
    }
}

/// Refresh every missing or stale subscription into `dir`. Returns the number
/// of files successfully updated. Avoids constructing an HTTP client when all
/// files are fresh.
pub fn refresh_subscriptions_if_stale(dir: &Path, subscriptions: &[FilterSubscription],
                                      max_age: Duration)
                                      -> usize {
    let now = SystemTime::now();
    let stale: Vec<&FilterSubscription> =
        subscriptions.iter()
                     .filter(|sub| needs_refresh(&dir.join(sub.file_name), now, max_age))
                     .collect();
    if stale.is_empty() {
        return 0;
    }

    let client =
        match reqwest::blocking::Client::builder().timeout(REQUEST_TIMEOUT)
                                                  .user_agent(concat!("Harbourlight/",
                                                                      env!("CARGO_PKG_VERSION")))
                                                  .build()
        {
            Ok(client) => client,
            Err(err) => {
                eprintln!("harbourlight-updater: failed to initialise HTTP client: {err}");
                return 0;
            }
        };

    let mut updated = 0;
    for sub in stale {
        let prev = read_validators(dir, sub.file_name);
        match fetch_subscription_conditional(&client, sub, &prev) {
            Ok(FetchResult::NotModified { validators }) => {
                let target = dir.join(sub.file_name);
                if let Err(err) = touch_file(&target) {
                    eprintln!("harbourlight-updater: failed to touch {}: {err}",
                              sub.file_name);
                }
                if validators != prev
                   && let Err(err) = write_validators(dir, sub.file_name, &validators)
                {
                    eprintln!("harbourlight-updater: failed to write validators for {}: {err}",
                              sub.file_name);
                }
                eprintln!("harbourlight-updater: {} unchanged (304 Not Modified)",
                          sub.name);
            }
            Ok(FetchResult::Updated { text, validators }) => {
                match write_atomic(dir, sub.file_name, &text) {
                    Ok(path) => {
                        if let Err(err) = write_validators(dir, sub.file_name, &validators) {
                            eprintln!("harbourlight-updater: failed to write validators for {}: {err}",
                                      sub.file_name);
                        }
                        eprintln!("harbourlight-updater: updated {} ({} bytes -> {})",
                                  sub.name,
                                  text.len(),
                                  path.display());
                        updated += 1;
                    }
                    Err(err) => {
                        eprintln!("harbourlight-updater: failed to write {}: {err}",
                                  sub.file_name);
                    }
                }
            }
            Err(err) => {
                eprintln!("harbourlight-updater: failed to refresh {}: {err}",
                          sub.name);
            }
        }
    }
    updated
}

/// Spawn a detached background thread that refreshes stale default
/// subscriptions without blocking window startup or navigation.
pub fn spawn_background_refresh(dir: PathBuf) {
    let spawned = std::thread::Builder::new().name("harbourlight-updater".to_owned())
                                             .spawn(move || {
                                                 refresh_subscriptions_if_stale(&dir,
                                                                      DEFAULT_SUBSCRIPTIONS,
                                                                      DEFAULT_REFRESH_INTERVAL);
                                             });
    if let Err(err) = spawned {
        eprintln!("harbourlight-updater: failed to spawn refresh thread: {err}");
    }
}
