//! Detection and batch rebuild of generated apps whose runtime shell predates
//! the launcher's bundled `harbourlight-shell`.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::SystemTime;

use harbourlight_config::{AppConfig, CONFIG_FILE_NAME};
use harbourlight_gen::{GenOptions, TargetPlatform, generate_app, sanitize_app_file_name};
use serde::Serialize;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::favicon::{FaviconFile, default_app_icon};
use crate::registry::{AppEntry, existing_bundle_icon, locate_shell_binary};

/// Per-app result of a batch rebuild.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RebuildOutcome {
    pub profile_id: Uuid,
    pub name:       String,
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
    let mut hex = String::with_capacity(64);
    for byte in hasher.finalize() {
        let _ = write!(&mut hex, "{byte:02x}");
    }
    Ok(hex)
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

/// Cached hash of the bundled shell, or `None` when it cannot be read.
pub fn current_shell_hash() -> Option<String> {
    cached_shell_sha256(&resolve_shell_binary().ok()?).ok()
}

/// An app is outdated when its bundle exists and was not built from the
/// current shell. Entries without a recorded hash (created before hashes were
/// tracked) count as outdated, since their shell version is unknown.
pub fn is_outdated(bundle_exists: bool, recorded: Option<&str>, current: Option<&str>) -> bool {
    bundle_exists && current.is_some_and(|current| recorded != Some(current))
}

/// Where the host platform places a bundle for `name` inside `output_dir`.
pub fn planned_app_path(output_dir: &Path, name: &str) -> PathBuf {
    let stem = sanitize_app_file_name(name);
    if cfg!(target_os = "macos") {
        output_dir.join(format!("{stem}.app"))
    }
    else {
        output_dir.join(stem)
    }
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

/// Regenerate `entry`'s bundle in place from the context's shell, keeping its
/// profile, bundle identifier, URL, theme, location and icon. Returns the
/// entry with the new shell hash recorded.
pub fn rebuild_entry(entry: &AppEntry, ctx: &RebuildContext<'_>) -> Result<AppEntry, String> {
    let output_dir = verify_rebuild_target(entry, ctx)?;
    let (_temp_icon, icon) = preserved_icon(&entry.app_path)?;
    let opts = GenOptions { name: entry.name.clone(),
                            url: entry.url.clone(),
                            shell_bin: ctx.shell_bin.to_path_buf(),
                            output_dir,
                            icon,
                            // Matches update_app/recreate_app: the shell refreshes shared
                            // lists at runtime, so bundle blocklists are not carried over.
                            blocklists: None,
                            bundle_id: Some(entry.bundle_id.clone()),
                            profile_id: Some(entry.profile_id),
                            theme: entry.theme,
                            sign: ctx.sign,
                            overwrite: true };
    let app_path = generate_app(&opts, TargetPlatform::host()).map_err(|e| e.to_string())?;
    Ok(AppEntry { app_path,
                  shell_sha256: Some(ctx.shell_sha256.to_owned()),
                  ..entry.clone() })
}

fn preserved_icon(app_path: &Path) -> Result<(FaviconFile, Option<PathBuf>), String> {
    let temp = match existing_bundle_icon(app_path) {
        Some(existing) => FaviconFile::copy_from(&existing)
            .map_err(|e| format!("Failed to preserve existing icon: {e}"))?,
        None => default_app_icon().map_err(|e| format!("Failed to load default icon: {e}"))?,
    };
    let path = temp.path().to_path_buf();
    Ok((temp, Some(path)))
}
