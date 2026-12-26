//! Serializes registry-mutating IPC commands.

use tauri::async_runtime::Mutex;

/// Managed state guarding the load, generate, and save sequence of `apps.json`
/// mutations.
///
/// An async mutex so the guard can be held across `.await` without blocking the
/// runtime.
#[derive(Default)]
pub struct RegistryLock(pub Mutex<()>);
