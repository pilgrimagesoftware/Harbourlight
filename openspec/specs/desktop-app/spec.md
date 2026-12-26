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
`launch_app`, `recreate_app`, and `delete_app` SHALL accept only a `profile_id`
present in `apps.json` and SHALL return an error for unknown IDs without
executing, creating, or removing arbitrary filesystem paths.

#### Scenario: Unknown profile ID
- **WHEN** `launch_app`, `recreate_app`, or `delete_app` is called with an ID
  not in `apps.json`
- **THEN** it returns an error without touching the filesystem or spawning a
  process

### Requirement: Confirmed app removal
Clicking **Remove** on an app card in `harbourlight-app` SHALL open a
confirmation modal dialog identifying the target app (and its path on disk when
present) with **Cancel** focused by default. `delete_app` SHALL be invoked
only after the user explicitly confirms; clicking **Cancel** or pressing
**Escape** SHALL close the dialog without deleting the bundle or mutating
`apps.json`.

#### Scenario: User cancels removal
- **WHEN** a user clicks **Remove** and then clicks **Cancel** or presses
  **Escape**
- **THEN** the dialog closes, `delete_app` is not called, and the app entry and
  bundle remain intact

#### Scenario: User confirms removal
- **WHEN** a user clicks **Remove** and then confirms inside the dialog
- **THEN** `delete_app` removes the registry entry and deletes the bundle on
  disk (if still present), leaving profile session storage untouched

### Requirement: Default icon fallback for created and recreated apps
When creating, recreating, or editing an app that has no explicit icon path,
site favicon option, or existing bundle icon, `harbourlight-app` SHALL supply
Harbourlight's bundled platform icon (`.icns` on macOS, `.ico` on Windows,
`.png` on Linux) via a temporary file deleted on drop so generated apps always
carry a valid icon in Finder and desktop launchers.

#### Scenario: Create or recreate app without custom icon
- **WHEN** a user creates or recreates an app without an icon path or favicon
- **THEN** the generated bundle includes Harbourlight's default icon and
  displays it instead of the OS generic application icon

### Requirement: Missing bundle recreation
When an entry in `apps.json` has `exists: false`, its app card SHALL display a
**Recreate** action that invokes `recreate_app`. `recreate_app` SHALL refuse to
overwrite an existing bundle or folder (`overwrite: false`), reuse the original
parent directory (falling back to the default apps directory when none exists),
preserve `profile_id`, `bundle_id`, `name`, `url`, and `theme`, and update
`apps.json` only if the regenerated path differs.

#### Scenario: Recreate deleted bundle
- **WHEN** a registered app's bundle is missing on disk and the user clicks
  **Recreate**
- **THEN** `recreate_app` regenerates the bundle with the original identity and
  settings and returns `exists: true`

#### Scenario: Refuse to overwrite existing bundle
- **WHEN** `recreate_app` is called for an entry whose bundle path already
  exists on disk
- **THEN** it returns `RegistryError::AlreadyExists` without modifying the
  existing bundle or `apps.json`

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
