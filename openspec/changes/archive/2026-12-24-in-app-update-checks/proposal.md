# Change: In-app update checking with configurable preferences

## Why

Users currently have to monitor GitHub Releases manually or run
`brew upgrade --cask harbourlight` to discover new Harbourlight releases.
`harbourlight-app` should check for newer stable releases automatically at a
user-configurable interval (and on demand), let users disable automatic checks,
and present the right upgrade path for Homebrew vs direct installs.

## What changes

- Add `crates/harbourlight-app/src/updates.rs` to query GitHub's
  `releases/latest` API, parse stable `MAJOR.MINOR.PATCH` tags, validate
  release URLs, detect macOS Homebrew cask installs, and open permitted URLs.
- Extend `AppSettings` in `crates/harbourlight-app/src/registry.rs` with
  `auto_check_updates` (default `true`), `update_check_frequency`
  (`daily` | `weekly` | `monthly`, default `daily`), and `last_update_check`.
- Add `get_update_preferences`, `set_update_preferences`, `check_for_updates`,
  and `open_release_url` Tauri IPC commands.
- Add **Check for updates**, **Update settings** (collapsible panel with
  enable/disable toggle and frequency selector), and a dismissible update
  banner to `crates/harbourlight-app/ui/`.
- Document the feature in `ADR-0010`, `docs/site/latest/getting-started.md`,
  and `docs/site/latest/configuration.md`.

## Non-goals

- In-place binary replacement or `tauri-plugin-updater` signing (deferred until
  Developer ID signing and notarisation are adopted; see `ADR-0005`).
- Running `brew upgrade --cask harbourlight` automatically in the background.
- Regenerating existing generated web-app bundles to swap in a newer
  `harbourlight-shell` while preserving custom icons.
- Notifying users about prerelease tags (`-alpha`, `-beta`, `-rc`).

## Related ADRs

- `ADR-0005` — Ad-hoc local signing for generated macOS bundles.
- `ADR-0009` — Desktop launcher app and macOS DMG packaging.
- `ADR-0010` — In-app update checking via GitHub Releases and Homebrew
  detection.
