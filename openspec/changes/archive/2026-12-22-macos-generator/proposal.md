## Why

Users should be able to create standalone macOS `.app` bundles from a prebuilt `harbourlight-shell` binary without installing Rust or editing plists and icons manually.

Related ADRs: ADR-0002, ADR-0003, ADR-0005.

## What Changes

- Add `crates/harbourlight-gen` (library + CLI) that creates `<output_dir>/<Name>.app` from `--name`, `--url`, `--shell`, and optional `--icon`, `--bundle-id`, `--profile-id`, `--no-sign`, and `--overwrite`.
- Reuse `harbourlight-config` for validation and `Contents/Resources/harbourlight.json`.
- Render XML-escaped `Contents/Info.plist` with `LSMinimumSystemVersion = 14.0`.
- Install `.icns` directly or convert `.png` → `AppIcon.icns` on macOS using `sips` and `iconutil`.
- Stage bundles in a sibling temp directory cleaned up on error and ad-hoc sign last with `codesign --force --deep --sign -`.

## Capabilities

### New Capabilities
- `macos-bundle-generator`: Generates and ad-hoc signs standalone macOS `.app` bundles from a prebuilt runtime shell.

### Modified Capabilities
- None.

## Non-Goals

- Windows executable/shortcut generation or Linux `.desktop`/AppImage packaging.
- Developer ID signing or notarisation (open decision in ADR-0005).
- GUI front end for the generator.
