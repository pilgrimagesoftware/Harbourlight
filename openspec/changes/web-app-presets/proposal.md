# Change: Curated web-app presets

## Why

Creating a new web app in `harbourlight-app` previously required entering the
display name and exact URL manually every time. A curated preset catalogue
reduces setup friction for common services while keeping fields editable and
avoiding third-party trademarked logos in the MIT repository.

## What changes

- Add `crates/harbourlight-app/src/presets.rs` defining `AppPreset` and the
  single static `DEFAULT_PRESETS` list (12 HTTPS presets grouped across Mail &
  Calendar, Messaging, Productivity, Media, and Social).
- Expose `list_presets` via Tauri IPC in `commands.rs` and `lib.rs`.
- Add an optional **Preset** `<select>` (`<optgroup>` by category) to the
  **New web app** form that prefills Name and URL in one click.
- Add unit tests in `crates/harbourlight-app/tests/presets.rs`.
- Document quick presets in `docs/site/latest/getting-started.md` (shipped in
  PR #52), `docs/architecture.md`, and `ADR-0011`.

## Non-goals

- Bundling third-party trademarked logos or favicons in the repository.
- Fetching remote favicons automatically when a preset is selected.
- Generating custom monogram icons (can be proposed separately).
- Syncing or persisting user-authored custom preset templates.

## Related ADRs

- `ADR-0009` — Desktop launcher app and macOS DMG packaging.
- `ADR-0011` — Curated web-app presets served from Rust without bundled logos.
