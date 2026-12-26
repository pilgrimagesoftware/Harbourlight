# macOS Bundle Generator Specification

## Purpose

Defines the behaviour of `harbourlight-gen` when packaging the prebuilt
`harbourlight-shell` runtime into a standalone macOS 14+ `.app` bundle.

## Requirements

### Requirement: Standalone macOS bundle creation
The generator SHALL build `<output_dir>/<sanitized-name>.app` containing
`Contents/MacOS/harbourlight-shell` (executable on Unix),
`Contents/Resources/harbourlight.json`, XML-escaped `Contents/Info.plist` with
`CFBundleInfoDictionaryVersion` (`6.0`), `CSResourcesFileMapped` (`true`), and
`LSMinimumSystemVersion` set to `14.0`, and optional
`Contents/Resources/AppIcon.icns`.

#### Scenario: Existing destination without overwrite
- **WHEN** the target `.app` already exists and `overwrite` is `false`
- **THEN** the generator returns `GenError::OutputExists` without modifying the
  existing bundle

#### Scenario: Invalid configuration or missing shell binary
- **WHEN** the app name is empty, the URL scheme is not `http`/`https`, the
  bundle ID contains invalid characters, or `shell_bin` does not exist
- **THEN** the generator returns a typed error and leaves no partial bundle
  behind

### Requirement: Ad-hoc local signing on macOS
When `sign` is `true` on macOS, the generator SHALL run
`codesign --force --deep --sign -` after writing all bundle contents.

#### Scenario: Signed bundle verification
- **WHEN** a bundle is generated on macOS with a real `harbourlight-shell`
  binary and `sign: true`
- **THEN** `codesign --verify --deep --strict` succeeds and `open` launches the
  app without a Gatekeeper prompt
