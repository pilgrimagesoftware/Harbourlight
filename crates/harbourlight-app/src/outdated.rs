//! Detection and batch rebuild of generated apps whose runtime shell predates
//! the launcher's bundled `harbourlight-shell`.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

use harbourlight_config::{AppConfig, CONFIG_FILE_NAME};
use harbourlight_gen::{GenOptions, TargetPlatform, generate_app};
use serde::Serialize;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::favicon::preserved_or_default_icon;
use crate::registry::planned_app_path;
use crate::registry::{AppEntry, RegistryError, generated_app_executable, locate_shell_binary};

/// Per-app result of a batch rebuild.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RebuildOutcome {
    pub profile_id: Uuid,
    /// `None` when the profile is not in the registry.
    pub name:       Option<String>,
    pub error:      Option<String>,
}

/// Hex-encoded SHA-256 of the file at `path`.
pub fn file_sha256(path: &Path) -> io::Result<String> {
    let mut hasher = Sha256::new();
    let mut file = File::open(path)?;
    let mut buf = [0_u8; 64 * 1024];
    loop {
        let read = file.read(&mut buf)?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    // sha2 0.11's output array has no `LowerHex` impl.
    Ok(hasher.finalize()
             .iter()
             .map(|byte| format!("{byte:02x}"))
             .collect())
}

/// Memoizes one file's SHA-256, keyed on `(path, mtime, len)` so an in-place
/// update of the file invalidates the entry without re-hashing on every call.
#[derive(Default)]
pub struct HashCache {
    entry:    Mutex<Option<(PathBuf, SystemTime, u64, String)>>,
    /// Number of times a file was actually hashed.
    computed: AtomicUsize,
}

impl HashCache {
    pub const fn new() -> Self {
        Self { entry:    Mutex::new(None),
               computed: AtomicUsize::new(0), }
    }

    /// Times the file was hashed rather than served from the cache.
    pub fn computations(&self) -> usize {
        self.computed.load(Ordering::Relaxed)
    }

    /// Cached [`file_sha256`]. The lock is held while hashing so concurrent
    /// callers wait for one hash instead of each computing their own.
    pub fn sha256(&self, path: &Path) -> io::Result<String> {
        let meta = fs::metadata(path)?;
        let (mtime, len) = (meta.modified()?, meta.len());
        let mut slot = self.entry.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((p, m, l, hash)) = slot.as_ref()
           && p == path
           && *m == mtime
           && *l == len
        {
            return Ok(hash.clone());
        }
        let hash = file_sha256(path)?;
        self.computed.fetch_add(1, Ordering::Relaxed);
        *slot = Some((path.to_path_buf(), mtime, len, hash.clone()));
        Ok(hash)
    }
}

static SHELL_HASH: HashCache = HashCache::new();

/// Hash of the bundled shell at `path`, cached across calls.
pub fn cached_shell_sha256(path: &Path) -> io::Result<String> {
    SHELL_HASH.sha256(path)
}

/// Path of the `harbourlight-shell` binary bundled next to the launcher.
pub fn resolve_shell_binary() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_dir = exe.parent()
                     .ok_or("launcher executable has no parent directory")?;
    locate_shell_binary(exe_dir).map_err(|e| e.to_string())
}

/// Logs the first shell locate/hash failure of the process; later failures
/// would repeat on every list refresh.
fn warn_shell_unreadable(detail: impl FnOnce() -> String) {
    static WARNED: OnceLock<()> = OnceLock::new();
    WARNED.get_or_init(|| eprintln!("harbourlight-app: WARN {}", detail()));
}

/// Cached hash of the shell at `located`, or `None` (with a one-time WARN)
/// when it cannot be found or read.
pub fn shell_hash_from(located: Result<PathBuf, String>) -> Option<String> {
    let path = match located {
        Ok(path) => path,
        Err(err) => {
            warn_shell_unreadable(|| format!("cannot locate bundled shell: {err}"));
            return None;
        }
    };
    match cached_shell_sha256(&path) {
        Ok(hash) => Some(hash),
        Err(err) => {
            warn_shell_unreadable(|| format!("cannot hash {}: {err}", path.display()));
            None
        }
    }
}

/// Cached hash of the bundled shell, or `None` when it cannot be read.
pub fn current_shell_hash() -> Option<String> {
    shell_hash_from(resolve_shell_binary())
}

/// Inputs shared by every rebuild in a batch.
pub struct RebuildContext<'a> {
    pub shell_bin:    &'a Path,
    pub shell_sha256: &'a str,
    pub sign:         bool,
    /// Directory generated apps must live under.
    pub apps_root:    &'a Path,
    /// Full registry, used to detect bundle paths claimed by another entry.
    pub registry:     &'a [AppEntry],
}

fn config_marker_path(app_path: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        app_path.join("Contents/Resources").join(CONFIG_FILE_NAME)
    }
    else {
        app_path.join(CONFIG_FILE_NAME)
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    if cfg!(target_os = "macos") {
        a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
    }
    else {
        a == b
    }
}

/// Checks that must pass before `entry.app_path` may be overwritten.
fn verify_rebuild_target(entry: &AppEntry, ctx: &RebuildContext<'_>) -> Result<PathBuf, String> {
    let meta = fs::symlink_metadata(&entry.app_path).map_err(|_| {
                                                        format!("App no longer exists at {}",
                                                                entry.app_path.display())
                                                    })?;
    if meta.file_type().is_symlink() {
        return Err(format!("Bundle path {} is a symbolic link; refusing to overwrite it",
                           entry.app_path.display()));
    }
    let output_dir = entry.app_path
                          .parent()
                          .map(Path::to_path_buf)
                          .ok_or("App path has no parent directory")?;
    // Rebuilding with overwrite must only ever replace this app's own bundle.
    if planned_app_path(&output_dir, &entry.name) != entry.app_path {
        return Err(format!("Bundle path {} does not match the app name; edit the app to fix it",
                           entry.app_path.display()));
    }
    let parent =
        fs::canonicalize(&output_dir).map_err(|e| format!("Cannot resolve app folder: {e}"))?;
    let root =
        fs::canonicalize(ctx.apps_root).map_err(|e| format!("Cannot resolve apps folder: {e}"))?;
    if !parent.starts_with(&root) {
        return Err(format!("Bundle path {} is outside the apps folder {}",
                           entry.app_path.display(),
                           ctx.apps_root.display()));
    }
    let marker = config_marker_path(&entry.app_path);
    let config = fs::read_to_string(&marker).ok()
                                            .and_then(|json| AppConfig::from_json(&json).ok());
    if config.is_none_or(|config| config.profile_id != entry.profile_id) {
        return Err(format!("{} is not a Harbourlight app bundle for this entry",
                           entry.app_path.display()));
    }
    if ctx.registry
          .iter()
          .any(|other| {
              other.profile_id != entry.profile_id && same_path(&other.app_path, &entry.app_path)
          })
    {
        return Err(format!("Another app shares the bundle path {}",
                           entry.app_path.display()));
    }
    Ok(output_dir)
}

/// Options regenerating `entry`'s bundle in place: same profile, bundle
/// identifier, URL, theme and name, overwriting the existing bundle.
pub fn rebuild_options(entry: &AppEntry, shell_bin: &Path, output_dir: PathBuf,
                       icon: Option<PathBuf>)
                       -> GenOptions {
    GenOptions { name: entry.name.clone(),
                 url: entry.url.clone(),
                 shell_bin: shell_bin.to_path_buf(),
                 output_dir,
                 icon,
                 // The shell refreshes shared lists at runtime, so bundle
                 // blocklists are not carried over.
                 blocklists: None,
                 bundle_id: Some(entry.bundle_id.clone()),
                 profile_id: Some(entry.profile_id),
                 theme: entry.theme,
                 sign: cfg!(target_os = "macos"),
                 overwrite: true }
}

/// Regenerate `entry`'s bundle in place from the context's shell, keeping its
/// profile, bundle identifier, URL, theme, location and icon. Returns the
/// entry with the new shell hash recorded.
///
/// Fail unless the file at `shell_bin` still hashes to `expected`.
pub fn verify_shell_unchanged(shell_bin: &Path, expected: &str) -> Result<(), String> {
    let current = file_sha256(shell_bin).map_err(|e| format!("Cannot verify bundled shell: {e}"))?;
    if current == expected {
        Ok(())
    }
    else {
        Err("Bundled shell changed while rebuilding; try again".to_owned())
    }
}

/// Regenerate `entry`'s bundle in place from the context's shell, keeping its
/// profile, bundle identifier, URL, theme, location and icon. Returns the
/// entry with the new shell hash recorded.
///
/// The recorded hash is that of the source shell. Re-hashing the source after
/// the copy rejects a shell swapped between hashing and copying, signed or
/// not. When the bundle is not signed, the copy inside it is hashed too;
/// signing rewrites the binary, so signed bundles cannot be compared this way.
///
/// On failure `generate_app` may already have replaced the bundle. The
/// registry hash is not updated, so the entry stays flagged as outdated and a
/// retry rebuilds it; no data is lost.
pub fn rebuild_entry(entry: &AppEntry, ctx: &RebuildContext<'_>) -> Result<AppEntry, String> {
    let output_dir = verify_rebuild_target(entry, ctx)?;
    let temp_icon = preserved_or_default_icon(&entry.app_path)?;
    let icon = Some(temp_icon.path().to_path_buf());
    let opts = GenOptions { sign: ctx.sign,
                            ..rebuild_options(entry, ctx.shell_bin, output_dir, icon) };
    let app_path = generate_app(&opts, TargetPlatform::host()).map_err(|e| e.to_string())?;
    verify_shell_unchanged(ctx.shell_bin, ctx.shell_sha256)?;
    if !ctx.sign {
        verify_shell_unchanged(&generated_app_executable(&app_path), ctx.shell_sha256)?;
    }
    Ok(AppEntry { app_path,
                  shell_sha256: Some(ctx.shell_sha256.to_owned()),
                  ..entry.clone() })
}

/// Most profiles one batch rebuild accepts.
pub const MAX_REBUILD_BATCH: usize = 256;

/// Parse profile IDs from the UI, dropping duplicates (first occurrence wins)
/// and rejecting batches above [`MAX_REBUILD_BATCH`].
pub fn parse_profile_ids(raw: &[String]) -> Result<Vec<Uuid>, String> {
    if raw.len() > MAX_REBUILD_BATCH {
        return Err(format!("Too many apps selected (limit {MAX_REBUILD_BATCH})"));
    }
    let mut seen = HashSet::with_capacity(raw.len());
    let mut ids = Vec::with_capacity(raw.len());
    for item in raw {
        let id = Uuid::parse_str(item).map_err(|e| format!("Invalid profile ID: {e}"))?;
        if seen.insert(id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

/// Outcomes of a batch plus the new shell hash of each rebuilt profile.
pub struct BatchResult {
    pub outcomes: Vec<RebuildOutcome>,
    pub rebuilt:  Vec<(Uuid, Option<String>)>,
}

/// Rebuild each of `ids` found in `ctx.registry`; unknown IDs and failures are
/// reported per app without stopping the batch.
pub fn rebuild_batch(ids: &[Uuid], ctx: &RebuildContext<'_>) -> BatchResult {
    let mut result = BatchResult { outcomes: Vec::with_capacity(ids.len()),
                                   rebuilt:  Vec::new(), };
    for &id in ids {
        let Some(entry) = ctx.registry.iter().find(|item| item.profile_id == id)
        else {
            result.outcomes
                  .push(RebuildOutcome { profile_id: id,
                                         name:       None,
                                         error:      Some(RegistryError::NotFound(id).to_string()), });
            continue;
        };
        let error = match rebuild_entry(entry, ctx) {
            Ok(rebuilt) => {
                result.rebuilt.push((id, rebuilt.shell_sha256));
                None
            }
            Err(err) => Some(err),
        };
        result.outcomes.push(RebuildOutcome { profile_id: id,
                                              name: Some(entry.name.clone()),
                                              error });
    }
    result
}

/// Record the new shell hash of each rebuilt profile still in `entries`.
pub fn apply_rebuilt(entries: &mut [AppEntry], rebuilt: Vec<(Uuid, Option<String>)>) {
    for (id, hash) in rebuilt {
        if let Some(entry) = entries.iter_mut().find(|item| item.profile_id == id) {
            entry.shell_sha256 = hash;
        }
    }
}
