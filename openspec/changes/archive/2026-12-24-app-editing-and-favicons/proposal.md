# Change: In-place app editing and optional site favicon fetching

## Why

Once an app was created in `harbourlight-app`, users could only launch or
remove it — editing a name, URL, colour scheme, or icon required deleting the
app and losing its `profile_id` and signed-in sessions. Separately, setting an
icon required locating a local `.png`, `.icns`, or `.ico` file manually even
when the target website already publishes a favicon or `apple-touch-icon`.

## What changes

- Add `crates/harbourlight-app/src/favicon.rs` to fetch a site's favicon on
  demand (bounded HTML scan, magic-byte validation, HTTPS downgrade guard,
  macOS ICO→PNG conversion via `sips`, RAII temp cleanup via `FaviconFile`).
- Add `existing_bundle_icon` in `crates/harbourlight-app/src/registry.rs` to
  locate existing bundle icons on macOS, Linux, and Windows.
- Refactor `create_app` and add `update_app` in `commands.rs` (sharing
  `resolve_icon` and `planned_app_path`), keeping `profile_id`, `bundle_id`,
  and existing icons intact on edit and handling renames safely.
- Add **Edit** buttons on app cards, an edit mode on the left panel (`Edit web
  app`, `Save changes`, `Cancel`, hidden presets, session-preservation note),
  and the **Use site favicon as icon** checkbox in `crates/harbourlight-app/ui/`.
- Add tests in `crates/harbourlight-app/tests/favicon.rs` and
  `crates/harbourlight-app/tests/registry.rs`.
- Record `ADR-0014` and update `docs/site/latest/{getting-started,configuration}.md`.

## Non-goals

- Automatic background favicon fetching while typing URLs or choosing presets.
- Decoding WebP/JPEG icons via extra image crates.
- Clearing or rotating `profile_id` during editing.
- Bundling third-party trademarked logos in the repository (`ADR-0011`).

## Related ADRs

- `ADR-0009` — Desktop launcher app and macOS DMG packaging.
- `ADR-0011` — Curated web-app presets served from Rust without bundled logos.
- `ADR-0014` — In-place app editing with preserved profiles and optional site
  favicon fetching.
