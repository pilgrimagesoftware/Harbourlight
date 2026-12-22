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

/// Download and validate a single filter-list subscription.
pub fn fetch_subscription(client: &reqwest::blocking::Client, sub: &FilterSubscription)
                          -> Result<String, UpdateError> {
    let response = client.get(sub.url).send()?.error_for_status()?;
    let bytes = read_bounded(response, MAX_SUBSCRIPTION_BYTES)?;
    let text = String::from_utf8(bytes)?;
    validate_subscription_text(&text)?;
    Ok(text)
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
        match fetch_subscription(&client, sub) {
            Ok(text) => match write_atomic(dir, sub.file_name, &text) {
                Ok(path) => {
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
            },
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
