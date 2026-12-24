## Context

`harbourlight-gen` is already a standalone library and CLI, and
`harbourlight-shell` reads `harbourlight.json` from beside its executable or
`../Resources/`. `harbourlight-app` sits in front of both with a minimal Tauri 2
window so desktop users can manage wrapped web apps without the terminal.

## Decisions

- **Vanilla HTML/CSS/JS frontend (`withGlobalTauri: true`)**: avoids Node/npm
  and frontend build tooling while matching Harbourlight's minimal dependency
  philosophy.
- **Registry-keyed IPC commands**: `launch_app` and `delete_app` accept only a
  `profile_id: Uuid` and resolve the app path from
  `<app_data_dir>/Harbourlight/apps.json`, never executing or deleting an
  arbitrary path passed from the webview.
- **Atomic registry persistence**: `apps.json` is written via a sibling temp
  file and `fs::rename`, preventing corruption on unexpected exit.
- **Bundled shell lookup**: `locate_shell_binary` checks
  `../Resources/harbourlight-shell` (macOS bundle layout) and then beside the
  executable (Linux/Windows/dev builds).
- **Packaging**: `cargo-packager` 0.11.8 builds `Harbourlight.app` and `.dmg`
  from `crates/harbourlight-app/` on macOS, reusing `before-packaging-command`
  to build and stage `harbourlight-shell` as a bundled resource.

## Risks / Trade-offs

- **Ad-hoc macOS signature**: Gatekeeper still quarantines browser downloads
  until Developer ID credentials are configured (documented in `getting-started.md`).
- **Missing/moved apps**: `list_apps` reports `exists: false` when an app's
  path is no longer on disk so the user can remove stale registry entries.
