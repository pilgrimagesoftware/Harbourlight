## Why

`harbourlight-shell` already locates `harbourlight.json` and `blocklists/*.txt`
beside the executable on Windows and Linux, but `harbourlight-gen` only emitted
macOS `.app` bundles. Users on Windows and Linux need first-class app outputs
with launcher integration.

Related ADRs: ADR-0002, ADR-0008.

## What Changes

- Add `TargetPlatform` (`macos`, `linux`, `windows`) and `--target` flag
  (defaulting to the host OS) to `crates/harbourlight-gen`.
- Add `generate_linux_app` producing `<out>/<Name>/` with
  `harbourlight-shell`, `harbourlight.json`, optional `blocklists/*.txt`,
  optional `icon.png`/`icon.svg`, and an escaped freedesktop `.desktop` file.
- Add `generate_windows_app` producing `<out>/<Name>/` with
  `harbourlight-shell.exe`, `harbourlight.json`, optional `blocklists/*.txt`,
  optional `icon.ico`, and (on Windows hosts) `<Name>.lnk` via `WScript.Shell`
  using environment variables.
- Add `generate_app(&GenOptions, TargetPlatform)` dispatching to the matching
  platform generator.
- Update `docs/architecture.md` and `docs/site/latest/getting-started.md`.

## Capabilities

### New Capabilities
- `cross-platform-generator`: Generates standalone app directories and native
  launcher metadata for Linux (`.desktop`) and Windows (`.exe` + `.lnk`)
  alongside macOS `.app` bundles.

## Non-Goals

- Generating `.deb`, `.rpm`, AppImage, Flatpak, or `.msi` installers.
- Installing shortcuts or `.desktop` files outside `--out`.
- Converting PNG icons to `.ico` or hand-rolling binary `.lnk` files on
  non-Windows hosts.
- Code signing Windows executables (Authenticode).
