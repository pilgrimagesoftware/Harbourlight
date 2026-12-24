## Why

Harbourlight needs a single prebuilt Tauri 2 runtime shell (`harbourlight-shell`) that loads per-app configuration at startup and isolates storage between copied apps without compiling Rust per app.

Related ADRs: ADR-0002, ADR-0003.

## What Changes

- Add `crates/harbourlight-shell` with no default window (`app.windows: []`).
- Locate `harbourlight.json` beside the executable or in macOS `../Resources/`.
- Create a single window titled from `config.name`, loading `config.url`, and setting `profile_identifier` from `config.profile_bytes()` (plus `data_directory` on Windows/Linux).
- Replace the mislabeled JPEG `icons/icon.png` with a valid 512×512 8-bit RGBA PNG.
- Install Tauri v2 Linux system dependencies in `.github/workflows/ci.yml` and ignore `**/gen/schemas/`.

## Capabilities

### New Capabilities
- `runtime-shell`: Loads per-app `harbourlight.json` at startup, opens one window, and isolates webview storage by `profile_id`.

### Modified Capabilities
- None.

## Non-Goals

- macOS 13 or older storage isolation fallback (decided in ADR-0003).
- Native ad/tracker blocking (covered by `macos-adblock`).
- App bundle generation (covered by `macos-generator`).
- Developer ID signing or notarisation (not planned; see ADR-0005 and ADR-0012).
