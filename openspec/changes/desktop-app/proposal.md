## Why

Shipping only CLI archives (`harbourlight-gen` + `harbourlight-shell`) forced
users into the terminal to create web apps. Users expect a launchable
Harbourlight desktop app and, on macOS, a downloadable `.dmg` containing
`Harbourlight.app`.

Related ADRs: ADR-0002, ADR-0005, ADR-0008, ADR-0009.

## What Changes

- Add `crates/harbourlight-app` (Tauri 2 desktop launcher & creator) with a
  minimal zero-bundler UI using the Harbourlight brand palette.
- Persist created app entries atomically in
  `<app_data_dir>/Harbourlight/apps.json`.
- Bundle `harbourlight-shell` as a resource inside `Harbourlight.app`
  (`Contents/Resources/harbourlight-shell`) so app generation works
  self-contained.
- Configure `cargo-packager` metadata in `crates/harbourlight-app/Cargo.toml`
  and update `.github/workflows/package.yml` to produce `Harbourlight.app` +
  `Harbourlight_<version>_aarch64.dmg` on macOS (verified with `codesign`),
  archives containing `harbourlight-app` + `harbourlight-shell` +
  `harbourlight-gen` on Linux/Windows, and a fan-in `SHA256SUMS`.

## Capabilities

### New Capabilities
- `desktop-app`: Desktop launcher and web-app creator with persistent registry,
  bundled runtime shell, and macOS `.app`/`.dmg` packaging.

## Non-Goals

- Editing existing apps, custom blocklist directory picker, or in-app filter
  list refresh controls (follow-up enhancements).
- Native OS file-picker dialog plugin (v1 accepts an optional icon file path).
- Linux `.deb`/`.AppImage`/`.rpm` and Windows NSIS/MSI installers (follow-up).
- Developer ID notarisation credentials (ADR-0005 remains open).
