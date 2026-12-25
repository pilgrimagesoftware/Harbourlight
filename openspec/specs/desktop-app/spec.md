# Desktop App Specification

## Purpose

Defines the Tauri 2 desktop launcher (`harbourlight-app`), its persistent
registry, bundled runtime shell lookup, and macOS `.app`/`.dmg` packaging.

## Requirements

### Requirement: Persistent web-app registry
`harbourlight-app` SHALL store created app entries atomically in
`<app_data_dir>/Harbourlight/apps.json` and report whether each entry's output
path currently exists on disk.

#### Scenario: Create, list, and delete round-trip
- **WHEN** a user creates an app with a valid name and `http`/`https` URL
- **THEN** the standalone app is generated via `harbourlight-gen`, recorded in
  `apps.json`, returned by `list_apps` with `exists: true`, and removed from
  both disk and `apps.json` on `delete_app`

#### Scenario: Reject invalid URL or empty name
- **WHEN** a user submits an empty name or non-`http`/`https` URL
- **THEN** `create_app` returns an error without creating a bundle or mutating
  `apps.json`

### Requirement: Bundled shell resolution
`harbourlight-app` SHALL locate `harbourlight-shell` in `../Resources/`
relative to its executable (macOS `.app` bundle layout) or beside its
executable (Linux, Windows, and development builds).

#### Scenario: Missing runtime shell binary
- **WHEN** `harbourlight-shell` is absent from both candidate locations
- **THEN** `locate_shell_binary` returns `RegistryError::ShellNotFound`

### Requirement: Safe launch and deletion by profile ID
`launch_app` and `delete_app` SHALL accept only a `profile_id` present in
`apps.json` and SHALL return an error for unknown IDs without executing or
removing arbitrary filesystem paths.

#### Scenario: Unknown profile ID
- **WHEN** `launch_app` or `delete_app` is called with an ID not in `apps.json`
- **THEN** it returns an error without touching the filesystem or spawning a
  process

### Requirement: macOS app and DMG packaging
`crates/harbourlight-app/Cargo.toml` SHALL define `[package.metadata.packager]`
metadata bundling `harbourlight-shell` and targeting macOS 14.0+, and
`.github/workflows/package.yml` SHALL build and verify `Harbourlight.app` and
`Harbourlight_<version>_aarch64.dmg` with `cargo-packager` and `codesign`.

#### Scenario: Signed DMG verification
- **WHEN** the macOS packaging job builds `Harbourlight.app` and `.dmg`
- **THEN** `codesign --verify --deep --strict` succeeds on both the bundle
  and the copy mounted from inside the `.dmg`

### Requirement: Default window dimensions and hidden-state enforcement
`crates/harbourlight-app/tauri.conf.json` SHALL open the main launcher window
at `960×760` (minimum `720×680`) so the **New web app** sidebar fits without
vertical clipping, and `crates/harbourlight-app/ui/app.css` SHALL enforce
`[hidden] { display: none !important; }` so layout rules cannot reveal hidden
controls.

#### Scenario: Full sidebar visible at default size
- **WHEN** `Harbourlight.app` opens at its default `960×760` window size
- **THEN** the top bar and entire **New web app** sidebar render without
  requiring scrolling, and elements marked `hidden` remain non-rendered
